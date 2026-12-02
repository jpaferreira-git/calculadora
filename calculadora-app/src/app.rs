//! A janela da calculadora: desenha a face, o visor e o teclado, e repassa
//! cliques e teclas do computador para o núcleo (`calc-core`).

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, vec2,
};

use calc_core::{Calculator, Key, LAYOUT};

use crate::lcd::{self, LcdStyle};
use crate::modern;

/// Tamanho da face em unidades lógicas; tudo é escalado a partir daqui.
pub const FACE: Vec2 = vec2(1000.0, 640.0);

mod color {
    use eframe::egui::Color32;
    pub const WINDOW: Color32 = Color32::from_rgb(0x12, 0x11, 0x10);
    pub const CASE: Color32 = Color32::from_rgb(0x1d, 0x1a, 0x17);
    pub const CASE_EDGE: Color32 = Color32::from_rgb(0x3d, 0x36, 0x2e);
    pub const METAL: Color32 = Color32::from_rgb(0xbf, 0xae, 0x80);
    pub const METAL_LINE: Color32 = Color32::from_rgba_premultiplied(0xff, 0xf6, 0xd8, 0x18);
    pub const METAL_DARK: Color32 = Color32::from_rgb(0x8a, 0x7a, 0x50);
    pub const BRAND: Color32 = Color32::from_rgb(0x3a, 0x31, 0x22);
    pub const BEZEL: Color32 = Color32::from_rgb(0x14, 0x14, 0x14);
    pub const LCD: Color32 = Color32::from_rgb(0xae, 0xb4, 0x99);
    pub const LCD_SHADE: Color32 = Color32::from_rgb(0x96, 0x9d, 0x82);
    pub const LCD_INK: Color32 = Color32::from_rgb(0x23, 0x26, 0x1e);
    pub const KEYBOARD: Color32 = Color32::from_rgb(0x29, 0x24, 0x1f);
    pub const KEY_TOP: Color32 = Color32::from_rgb(0x17, 0x17, 0x17);
    pub const KEY_FRONT: Color32 = Color32::from_rgb(0x2a, 0x2a, 0x2a);
    pub const KEY_EDGE: Color32 = Color32::from_rgb(0x45, 0x45, 0x45);
    pub const WHITE: Color32 = Color32::from_rgb(0xf2, 0xf2, 0xf2);
    pub const GOLD: Color32 = Color32::from_rgb(0xe2, 0xa9, 0x3c);
    pub const BLUE: Color32 = Color32::from_rgb(0x72, 0xb9, 0xf0);
    pub const F_TOP: Color32 = Color32::from_rgb(0xe3, 0xa3, 0x3a);
    pub const F_FRONT: Color32 = Color32::from_rgb(0xbf, 0x84, 0x22);
    pub const G_TOP: Color32 = Color32::from_rgb(0x4f, 0x9b, 0xe0);
    pub const G_FRONT: Color32 = Color32::from_rgb(0x36, 0x7c, 0xbd);
    pub const BLACK: Color32 = Color32::from_rgb(0x10, 0x10, 0x10);
}

// Geometria do teclado (unidades lógicas).
pub(crate) const KEY_X0: f32 = 52.0;
pub(crate) const KEY_PITCH_X: f32 = 92.0;
pub(crate) const KEY_W: f32 = 70.0;
pub(crate) const KEY_ROWS_Y: [f32; 4] = [246.0, 344.0, 442.0, 540.0];
const KEY_H: f32 = 54.0;
const KEY_TOP_H: f32 = 36.0;

/// Chaves do estado da calculadora e do visual no armazenamento do eframe.
const STATE_KEY: &str = "calculadora";
const THEME_KEY: &str = "visual";

/// Botão do visual clássico que troca para o moderno (unidades lógicas).
const CLASSIC_TOGGLE: (f32, f32, f32, f32) = (766.0, 140.0, 894.0, 166.0);

/// Os dois visuais disponíveis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    /// Inspirado na calculadora original: metal, LCD e teclas com face frontal.
    #[default]
    Classic,
    /// Escuro e plano, com a pilha inteira no visor.
    Modern,
}

impl Theme {
    pub fn name(self) -> &'static str {
        match self {
            Theme::Classic => "classico",
            Theme::Modern => "moderno",
        }
    }

    pub fn from_name(name: &str) -> Option<Theme> {
        match name {
            "classico" | "clássico" => Some(Theme::Classic),
            "moderno" => Some(Theme::Modern),
            _ => None,
        }
    }

    fn other(self) -> Theme {
        match self {
            Theme::Classic => Theme::Modern,
            Theme::Modern => Theme::Classic,
        }
    }
}

/// Opções de linha de comando para gerar uma captura de tela e sair.
#[derive(Default, Clone)]
pub struct Screenshot {
    pub path: PathBuf,
    pub keys: Option<String>,
    pub theme: Option<Theme>,
}

pub struct CalcApp {
    calc: Calculator,
    theme: Theme,
    power: bool,
    pressed: Option<(Key, Instant)>,
    help: bool,
    screenshot: Option<Screenshot>,
    frames: u32,
    shot_done: Arc<AtomicBool>,
    /// Momento da última mudança, para garantir que o salvamento automático
    /// aconteça mesmo sem novos eventos na janela.
    changed_at: Option<Instant>,
}

impl CalcApp {
    /// Cria a calculadora. Fora do modo de captura, recupera o estado salvo
    /// na última vez (memória contínua).
    pub fn new(storage: Option<&dyn eframe::Storage>, screenshot: Option<Screenshot>) -> Self {
        let storage = if screenshot.is_none() { storage } else { None };
        let mut calc: Calculator = storage.and_then(|s| eframe::get_value(s, STATE_KEY)).unwrap_or_default();
        let theme = screenshot
            .as_ref()
            .and_then(|s| s.theme)
            .or_else(|| storage.and_then(|s| eframe::get_value::<String>(s, THEME_KEY)).and_then(|n| Theme::from_name(&n)))
            .unwrap_or_default();
        if let Some(keys) = screenshot.as_ref().and_then(|s| s.keys.as_deref())
            && let Err(e) = calc.run(keys) {
                eprintln!("{e}");
            }
        CalcApp {
            calc,
            theme,
            power: true,
            pressed: None,
            help: false,
            screenshot,
            frames: 0,
            shot_done: Arc::new(AtomicBool::new(false)),
            changed_at: None,
        }
    }

    fn press(&mut self, key: Key) {
        self.pressed = Some((key, Instant::now()));
        self.changed_at = Some(Instant::now());
        if key == Key::On {
            self.power = !self.power;
            self.calc.press(Key::On);
            return;
        }
        if self.power {
            self.calc.press(key);
        }
    }

    fn handle_keyboard(&mut self, ctx: &egui::Context) {
        let events = ctx.input(|i| i.events.clone());
        for event in events {
            match event {
                egui::Event::Copy => ctx.copy_text(self.calc.x_text()),
                egui::Event::Paste(text) => {
                    if self.power {
                        match parse_number(&text, self.calc.comma_decimal) {
                            Some(v) => {
                                self.calc.input_value(v);
                                self.changed_at = Some(Instant::now());
                            }
                            None => eprintln!("não é um número: {text}"),
                        }
                    }
                }
                egui::Event::Text(text) => {
                    for c in text.chars() {
                        if let Some(k) = key_for_char(c) {
                            self.press(k);
                        }
                    }
                }
                egui::Event::Key { key, pressed: true, modifiers, .. } if !modifiers.ctrl && !modifiers.command => match key {
                    egui::Key::Enter => self.press(Key::Enter),
                    egui::Key::Backspace | egui::Key::Delete => self.press(Key::Clx),
                    egui::Key::Escape => self.calc.press(Key::On),
                    egui::Key::F1 => self.help = !self.help,
                    egui::Key::F2 => self.toggle_theme(),
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn toggle_theme(&mut self) {
        self.theme = self.theme.other();
        self.changed_at = Some(Instant::now());
    }

    fn take_screenshot_if_requested(&mut self, ctx: &egui::Context) {
        let Some(shot) = &self.screenshot else { return };
        self.frames += 1;
        if self.shot_done.load(Ordering::SeqCst) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if self.frames == 3 {
            let path = shot.path.clone();
            let done = self.shot_done.clone();
            let ctx2 = ctx.clone();
            ctx.request_screenshot(move |image| {
                let [w, h] = image.resolution();
                let bytes: Vec<u8> = image.pixels().iter().flat_map(|c| c.to_array()).collect();
                if let Err(e) = image::save_buffer(&path, &bytes, w as u32, h as u32, image::ColorType::Rgba8) {
                    eprintln!("não foi possível salvar {}: {e}", path.display());
                }
                done.store(true, Ordering::SeqCst);
                ctx2.request_repaint();
            });
        }
        ctx.request_repaint();
    }
}

/// Atalhos do teclado do computador.
pub fn key_for_char(c: char) -> Option<Key> {
    if let Some(d) = c.to_digit(10) {
        return Key::from_digit(d as u8);
    }
    Some(match c {
        '.' | ',' => Key::Dot,
        '+' => Key::Add,
        '-' => Key::Sub,
        '*' => Key::Mul,
        '/' => Key::Div,
        '%' => Key::Pct,
        '^' => Key::Yx,
        'f' | 'F' => Key::F,
        'g' | 'G' => Key::G,
        'n' | 'N' => Key::N,
        'i' | 'I' => Key::I,
        'p' | 'P' => Key::Pv,
        'm' | 'M' => Key::Pmt,
        'v' | 'V' => Key::Fv,
        'c' | 'C' => Key::Chs,
        'e' | 'E' => Key::Eex,
        's' | 'S' => Key::Sto,
        'r' | 'R' => Key::Rcl,
        'x' | 'X' => Key::Swap,
        'd' | 'D' => Key::RollDown,
        _ => return None,
    })
}

/// Lê um número colado, aceitando "1,234.56", "1.234,56", "1234,5" ou
/// "-2.5e3". Quando o separador é ambíguo (como em "1,234"), segue o modo
/// decimal atual da calculadora.
pub fn parse_number(text: &str, comma_decimal: bool) -> Option<f64> {
    let t: String = text.trim().chars().filter(|c| !c.is_whitespace()).collect();
    if t.is_empty() {
        return None;
    }
    let (mantissa, exponent) = match t.find(['e', 'E']) {
        Some(k) => (&t[..k], Some(&t[k + 1..])),
        None => (t.as_str(), None),
    };
    let dots = mantissa.matches('.').count();
    let commas = mantissa.matches(',').count();
    let decimal = match (dots, commas) {
        (0, 0) => None,
        (_, 0) | (0, _) => {
            let sep = if dots > 0 { '.' } else { ',' };
            let count = dots + commas;
            let after = mantissa.len() - mantissa.rfind(sep).unwrap() - 1;
            if count > 1 {
                None // só separadores de milhar
            } else if after == 3 {
                // ambíguo: decide pelo modo da calculadora
                let mode_sep = if comma_decimal { ',' } else { '.' };
                (sep == mode_sep).then_some(sep)
            } else {
                Some(sep)
            }
        }
        _ => {
            // os dois aparecem: o último é o decimal
            if mantissa.rfind('.') > mantissa.rfind(',') { Some('.') } else { Some(',') }
        }
    };
    let mut clean: String = mantissa
        .chars()
        .filter_map(|c| match c {
            '.' | ',' if Some(c) == decimal => Some('.'),
            '.' | ',' => None,
            _ => Some(c),
        })
        .collect();
    if let Some(e) = exponent {
        clean.push('e');
        clean.push_str(e);
    }
    clean.parse::<f64>().ok().filter(|v| v.is_finite())
}

const HELP: &[(&str, &str)] = &[
    ("0–9  .  ,", "dígitos e ponto decimal"),
    ("Enter", "ENTER"),
    ("+ − * /", "operações"),
    ("Backspace", "CLx"),
    ("f  g", "teclas de prefixo"),
    ("n i p m v", "n, i, PV, PMT, FV"),
    ("c  e", "CHS, EEX"),
    ("s  r", "STO, RCL"),
    ("x  d", "x≷y, R↓"),
    ("%  ^", "%, yˣ"),
    ("Esc", "cancela f, g, STO ou RCL"),
    ("botão direito em ON", "ponto ou vírgula decimal"),
    ("Ctrl+C  Ctrl+V", "copia o visor, cola um número"),
    ("F2", "troca entre o visual clássico e o moderno"),
    ("F1", "mostra ou esconde esta ajuda"),
];

/// Converte coordenadas lógicas da face para a tela.
#[derive(Clone, Copy)]
pub(crate) struct Frame {
    origin: Pos2,
    scale: f32,
}

impl Frame {
    pub(crate) fn pos(&self, x: f32, y: f32) -> Pos2 {
        self.origin + vec2(x, y) * self.scale
    }

    pub(crate) fn rect(&self, x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        Rect::from_min_max(self.pos(x0, y0), self.pos(x1, y1))
    }

    pub(crate) fn len(&self, v: f32) -> f32 {
        v * self.scale
    }

    pub(crate) fn font(&self, size: f32) -> FontId {
        FontId::proportional(size * self.scale)
    }

    fn bold(&self, size: f32) -> FontId {
        FontId::new(size * self.scale, egui::FontFamily::Name(crate::fonts::BOLD.into()))
    }

    pub(crate) fn radius(&self, r: f32) -> CornerRadius {
        CornerRadius::same((r * self.scale).round().clamp(0.0, 255.0) as u8)
    }
}

fn key_rect(row: usize, col: usize) -> (f32, f32, f32, f32) {
    let x = KEY_X0 + KEY_PITCH_X * col as f32;
    let y = KEY_ROWS_Y[row];
    if row == 2 && col == 5 {
        // ENTER ocupa duas linhas.
        return (x, y, x + KEY_W, KEY_ROWS_Y[3] + KEY_H);
    }
    (x, y, x + KEY_W, y + KEY_H)
}

impl eframe::App for CalcApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        if self.screenshot.is_none() {
            eframe::set_value(storage, STATE_KEY, &self.calc);
            eframe::set_value(storage, THEME_KEY, &self.theme.name().to_string());
        }
    }

    fn auto_save_interval(&self) -> Duration {
        Duration::from_secs(5)
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_keyboard(&ctx);

        let full = ui.max_rect();
        let (_, painter) = ui.allocate_painter(full.size(), Sense::hover());
        let window = if self.theme == Theme::Modern { modern::color::WINDOW } else { color::WINDOW };
        painter.rect_filled(full, 0.0, window);

        let scale = (full.width() / FACE.x).min(full.height() / FACE.y);
        let origin = full.center() - FACE * scale / 2.0;
        let f = Frame { origin, scale };

        match self.theme {
            Theme::Classic => {
                self.draw_case(&painter, f);
                self.draw_display(&painter, f);
            }
            Theme::Modern => {
                modern::draw_case(&painter, f);
                modern::draw_display(&painter, f, &self.calc, self.power);
            }
        }
        self.draw_theme_toggle(ui, &painter, f);
        self.draw_keyboard(ui, &painter, f);
        if self.help {
            draw_help(&painter, f);
        }

        if let Some((_, t)) = self.pressed {
            let left = Duration::from_millis(130).saturating_sub(t.elapsed());
            if left.is_zero() {
                self.pressed = None;
            }
            ctx.request_repaint_after(left);
        }
        // O eframe só salva automaticamente quando desenha um quadro; depois
        // de uma mudança, pedimos um quadro passado o intervalo de salvamento.
        if let Some(t) = self.changed_at {
            let wait = self.auto_save_interval() + Duration::from_millis(500);
            match wait.checked_sub(t.elapsed()) {
                Some(left) => ctx.request_repaint_after(left),
                None => self.changed_at = None,
            }
        }
        self.take_screenshot_if_requested(&ctx);
    }
}

impl CalcApp {
    fn draw_case(&self, p: &Painter, f: Frame) {
        // Corpo
        p.rect_filled(f.rect(0.0, 0.0, FACE.x, FACE.y), f.radius(28.0), color::CASE);
        p.rect_stroke(f.rect(0.0, 0.0, FACE.x, FACE.y), f.radius(28.0), Stroke::new(f.len(2.0), color::CASE_EDGE), StrokeKind::Inside);

        // Painel superior de metal escovado
        let top = f.rect(16.0, 16.0, FACE.x - 16.0, 198.0);
        p.rect_filled(top, f.radius(18.0), color::METAL);
        let mut y = 22.0;
        while y < 194.0 {
            p.line_segment([f.pos(30.0, y), f.pos(FACE.x - 30.0, y)], Stroke::new(f.len(1.0), color::METAL_LINE));
            y += 3.0;
        }
        p.rect_stroke(top, f.radius(18.0), Stroke::new(f.len(1.5), color::METAL_DARK), StrokeKind::Inside);

        // Nome no canto, sem logotipos
        p.text(f.pos(830.0, 82.0), Align2::CENTER_CENTER, "CALCULADORA", f.font(22.0), color::BRAND);
        p.text(f.pos(830.0, 112.0), Align2::CENTER_CENTER, "FINANCEIRA  RPN", f.font(14.0), color::BRAND);

        // Área do teclado
        let kb = f.rect(16.0, 208.0, FACE.x - 16.0, FACE.y - 16.0);
        p.rect_filled(kb, f.radius(16.0), color::KEYBOARD);
        p.line_segment([f.pos(40.0, 210.0), f.pos(FACE.x - 40.0, 210.0)], Stroke::new(f.len(1.5), color::METAL_DARK));
    }

    fn draw_display(&self, p: &Painter, f: Frame) {
        let bezel = f.rect(58.0, 36.0, 664.0, 172.0);
        p.rect_filled(bezel, f.radius(8.0), color::BEZEL);
        let glass = f.rect(74.0, 50.0, 648.0, 158.0);
        p.rect_filled(glass, f.radius(3.0), color::LCD);
        p.rect_stroke(glass, f.radius(3.0), Stroke::new(f.len(3.0), color::LCD_SHADE), StrokeKind::Inside);
        if !self.power {
            return;
        }
        let state = self.calc.display();
        let blink_off = state.blinking && (p.ctx().input(|i| i.time) * 2.0) as i64 % 2 == 1;
        if state.blinking {
            p.ctx().request_repaint_after(Duration::from_millis(250));
        }
        if !blink_off {
            lcd::draw(p, glass, &state.text, state.annunciators, &LcdStyle { ink: color::LCD_INK }, f.scale);
        }
    }

    fn draw_theme_toggle(&mut self, ui: &mut Ui, p: &Painter, f: Frame) {
        let (x0, y0, x1, y1) = if self.theme == Theme::Modern { modern::TOGGLE } else { CLASSIC_TOGGLE };
        let rect = f.rect(x0, y0, x1, y1);
        let resp = ui
            .interact(rect, ui.scope_id().with("visual"), Sense::click())
            .on_hover_text("Trocar o visual (F2)")
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        match self.theme {
            Theme::Modern => modern::draw_toggle(p, f, resp.hovered()),
            Theme::Classic => {
                let fill = if resp.hovered() { color::METAL_LINE.gamma_multiply(4.0) } else { Color32::TRANSPARENT };
                p.rect_filled(rect, f.radius(13.0), fill);
                p.rect_stroke(rect, f.radius(13.0), Stroke::new(f.len(1.2), color::METAL_DARK), StrokeKind::Inside);
                p.text(rect.center(), Align2::CENTER_CENTER, "Visual moderno", f.font(13.0), color::BRAND);
            }
        }
        if resp.clicked() {
            self.toggle_theme();
        }
    }

    fn draw_keyboard(&mut self, ui: &mut Ui, p: &Painter, f: Frame) {
        if self.theme == Theme::Modern {
            modern::draw_clear_bracket(p, f);
        } else {
            self.draw_clear_bracket(p, f);
        }

        let mut clicked = None;
        let mut toggle_theme = false;
        for (row, keys) in LAYOUT.iter().enumerate() {
            for (col, key) in keys.iter().enumerate() {
                let Some(key) = *key else { continue };
                let (x0, y0, x1, y1) = key_rect(row, col);
                let rect = f.rect(x0, y0, x1, y1);
                let resp = ui.interact(rect, ui.scope_id().with(("tecla", row, col)), Sense::click());
                if resp.clicked() {
                    clicked = Some(key);
                }
                if key == Key::On {
                    resp.context_menu(|ui| {
                        let label = if self.calc.comma_decimal { "Usar ponto decimal" } else { "Usar vírgula decimal" };
                        if ui.button(label).clicked() {
                            self.calc.toggle_decimal_separator();
                            self.changed_at = Some(Instant::now());
                            ui.close();
                        }
                        let label = if self.theme == Theme::Modern { "Visual clássico" } else { "Visual moderno" };
                        if ui.button(label).clicked() {
                            toggle_theme = true;
                            ui.close();
                        }
                    });
                }
                let pressed = resp.is_pointer_button_down_on() || self.pressed.is_some_and(|(k, _)| k == key);
                match self.theme {
                    Theme::Classic => draw_key(p, f, key, (x0, y0, x1, y1), resp.hovered(), pressed),
                    Theme::Modern => modern::draw_key(p, f, key, (x0, y0, x1, y1), resp.hovered(), pressed),
                }
            }
        }
        if let Some(k) = clicked {
            self.press(k);
        }
        if toggle_theme {
            self.toggle_theme();
        }
    }

    fn draw_clear_bracket(&self, p: &Painter, f: Frame) {
        // Colchete "CLEAR" sobre as funções de limpar (linha 3, colunas 2 a 6).
        let (bx0, by) = (KEY_X0 + KEY_PITCH_X + 6.0, KEY_ROWS_Y[2] - 30.0);
        let bx1 = KEY_X0 + KEY_PITCH_X * 5.0 + KEY_W - 6.0;
        let stroke = Stroke::new(f.len(1.3), color::GOLD);
        let mid = (bx0 + bx1) / 2.0;
        p.line_segment([f.pos(bx0, by + 6.0), f.pos(bx0, by)], stroke);
        p.line_segment([f.pos(bx0, by), f.pos(mid - 34.0, by)], stroke);
        p.line_segment([f.pos(mid + 34.0, by), f.pos(bx1, by)], stroke);
        p.line_segment([f.pos(bx1, by), f.pos(bx1, by + 6.0)], stroke);
        p.text(f.pos(mid, by), Align2::CENTER_CENTER, "CLEAR", f.font(12.0), color::GOLD);
    }
}

fn draw_key(p: &Painter, f: Frame, key: Key, (x0, y0, x1, y1): (f32, f32, f32, f32), hovered: bool, pressed: bool) {
    let labels = key.labels();
    let (top, front, ink) = match key {
        Key::F => (color::F_TOP, color::F_FRONT, color::BLACK),
        Key::G => (color::G_TOP, color::G_FRONT, color::BLACK),
        _ => (color::KEY_TOP, color::KEY_FRONT, color::WHITE),
    };
    let top = if hovered && !pressed { top.gamma_multiply(1.25) } else { top };
    let dy = if pressed { 2.0 } else { 0.0 };

    // Rótulo dourado acima da tecla
    if !labels.gold.is_empty() {
        p.text(f.pos((x0 + x1) / 2.0, y0 - 12.0), Align2::CENTER_CENTER, labels.gold, f.font(12.5), color::GOLD);
    }

    // Sombra e corpo da tecla
    p.rect_filled(f.rect(x0 + 1.0, y0 + 3.0, x1 + 1.0, y1 + 3.0), f.radius(6.0), Color32::from_black_alpha(140));
    let body = f.rect(x0, y0 + dy, x1, y1 + dy);
    p.rect_filled(body, f.radius(6.0), front);
    let top_h = if key == Key::Enter { (y1 - y0) - (KEY_H - KEY_TOP_H) } else { KEY_TOP_H };
    let face = f.rect(x0, y0 + dy, x1, y0 + dy + top_h);
    p.rect_filled(face, f.radius(6.0), top);
    p.rect_stroke(body, f.radius(6.0), Stroke::new(f.len(1.0), color::KEY_EDGE), StrokeKind::Inside);

    // Rótulo principal
    let cx = (x0 + x1) / 2.0;
    if key == Key::Enter {
        let letters = ["E", "N", "T", "E", "R"];
        let step = (top_h - 16.0) / letters.len() as f32;
        for (k, l) in letters.iter().enumerate() {
            let y = y0 + dy + 10.0 + step * (k as f32 + 0.5);
            p.text(f.pos(cx, y), Align2::CENTER_CENTER, *l, f.bold(16.0), ink);
        }
    } else {
        let size = match labels.primary.chars().count() {
            _ if key.digit().is_some() => 23.0,
            1 if !labels.primary.chars().all(char::is_alphabetic) => 24.0, // ÷ × − + ·
            n if n > 3 => 15.0,
            _ => 18.0,
        };
        p.text(f.pos(cx, y0 + dy + top_h / 2.0), Align2::CENTER_CENTER, labels.primary, f.bold(size), ink);
    }

    // Rótulo azul na face frontal
    if !labels.blue.is_empty() {
        let front_mid = y0 + dy + top_h + (KEY_H - KEY_TOP_H) / 2.0;
        p.text(f.pos(cx, front_mid), Align2::CENTER_CENTER, labels.blue, f.font(12.5), color::BLUE);
    }
}

fn draw_help(p: &Painter, f: Frame) {
    let area = f.rect(150.0, 206.0, 850.0, 632.0);
    p.rect_filled(area, f.radius(12.0), Color32::from_black_alpha(230));
    p.rect_stroke(area, f.radius(12.0), Stroke::new(f.len(1.5), color::GOLD), StrokeKind::Inside);
    p.text(f.pos(500.0, 230.0), Align2::CENTER_CENTER, "Atalhos do teclado", f.font(20.0), color::GOLD);
    for (k, (keys, what)) in HELP.iter().enumerate() {
        let y = 260.0 + 25.0 * k as f32;
        p.text(f.pos(480.0, y), Align2::RIGHT_CENTER, *keys, f.font(15.0), color::WHITE);
        p.text(f.pos(500.0, y), Align2::LEFT_CENTER, *what, f.font(15.0), color::BLUE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colar_numeros() {
        assert_eq!(parse_number("1,234.56", false), Some(1234.56));
        assert_eq!(parse_number("1.234,56", false), Some(1234.56));
        assert_eq!(parse_number("1234,5", false), Some(1234.5));
        assert_eq!(parse_number(" -2.5e3 ", false), Some(-2500.0));
        assert_eq!(parse_number("1.234.567", true), Some(1_234_567.0));
        assert_eq!(parse_number("1,234", false), Some(1234.0));
        assert_eq!(parse_number("1,234", true), Some(1.234));
        assert_eq!(parse_number("abc", false), None);
    }

    #[test]
    fn nomes_dos_visuais() {
        for t in [Theme::Classic, Theme::Modern] {
            assert_eq!(Theme::from_name(t.name()), Some(t));
            assert_ne!(t.other(), t);
        }
        assert_eq!(Theme::from_name("outro"), None);
    }

    #[test]
    fn atalhos() {
        assert_eq!(key_for_char('7'), Some(Key::D7));
        assert_eq!(key_for_char('p'), Some(Key::Pv));
        assert_eq!(key_for_char(','), Some(Key::Dot));
        assert_eq!(key_for_char('?'), None);
    }

    #[test]
    fn teclas_nao_se_sobrepoem() {
        let mut rects = Vec::new();
        for (row, keys) in LAYOUT.iter().enumerate() {
            for (col, key) in keys.iter().enumerate() {
                if key.is_some() {
                    rects.push(key_rect(row, col));
                }
            }
        }
        for (a, ra) in rects.iter().enumerate() {
            for rb in rects.iter().skip(a + 1) {
                let overlap = ra.0 < rb.2 && rb.0 < ra.2 && ra.1 < rb.3 && rb.1 < ra.3;
                assert!(!overlap, "{ra:?} {rb:?}");
            }
        }
    }
}
