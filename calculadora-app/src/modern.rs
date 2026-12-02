//! Visual moderno: superfícies escuras e planas, teclas arredondadas com
//! cores de destaque e um visor que mostra a pilha inteira (T, Z, Y e X).

use eframe::egui::{Align2, Color32, Painter, Stroke, StrokeKind};

use calc_core::display::format_number;
use calc_core::{Calculator, Key};

use crate::app::{FACE, Frame, KEY_ROWS_Y, KEY_W, KEY_X0, KEY_PITCH_X};

pub mod color {
    use eframe::egui::Color32;
    pub const WINDOW: Color32 = Color32::from_rgb(0x0b, 0x0d, 0x12);
    pub const CASE: Color32 = Color32::from_rgb(0x14, 0x18, 0x21);
    pub const CASE_EDGE: Color32 = Color32::from_rgb(0x24, 0x2b, 0x38);
    pub const SCREEN: Color32 = Color32::from_rgb(0x0d, 0x11, 0x18);
    pub const SCREEN_EDGE: Color32 = Color32::from_rgb(0x22, 0x2a, 0x37);
    pub const TEXT: Color32 = Color32::from_rgb(0xe8, 0xec, 0xf3);
    pub const MUTED: Color32 = Color32::from_rgb(0x67, 0x72, 0x84);
    pub const FAINT: Color32 = Color32::from_rgb(0x3a, 0x43, 0x52);
    pub const ERROR: Color32 = Color32::from_rgb(0xff, 0x6b, 0x6b);
    pub const KEY: Color32 = Color32::from_rgb(0x1e, 0x24, 0x31);
    pub const KEY_DIGIT: Color32 = Color32::from_rgb(0x28, 0x30, 0x40);
    pub const KEY_OP: Color32 = Color32::from_rgb(0x24, 0x2f, 0x48);
    pub const OP_TEXT: Color32 = Color32::from_rgb(0x9c, 0xc2, 0xff);
    pub const AMBER: Color32 = Color32::from_rgb(0xf5, 0xa5, 0x24);
    pub const SKY: Color32 = Color32::from_rgb(0x38, 0xbd, 0xf8);
    pub const INDIGO: Color32 = Color32::from_rgb(0x63, 0x66, 0xf1);
    pub const DARK_TEXT: Color32 = Color32::from_rgb(0x10, 0x14, 0x1c);
}

/// Área do botão que troca o visual, em unidades lógicas.
pub const TOGGLE: (f32, f32, f32, f32) = (812.0, 40.0, 948.0, 68.0);

pub fn draw_case(p: &Painter, f: Frame) {
    p.rect_filled(f.rect(0.0, 0.0, FACE.x, FACE.y), f.radius(32.0), color::CASE);
    p.rect_stroke(f.rect(0.0, 0.0, FACE.x, FACE.y), f.radius(32.0), Stroke::new(f.len(1.5), color::CASE_EDGE), StrokeKind::Inside);
}

pub fn draw_display(p: &Painter, f: Frame, calc: &Calculator, power: bool) {
    let screen = f.rect(28.0, 24.0, FACE.x - 28.0, 196.0);
    p.rect_filled(screen, f.radius(22.0), color::SCREEN);
    p.rect_stroke(screen, f.radius(22.0), Stroke::new(f.len(1.0), color::SCREEN_EDGE), StrokeKind::Inside);
    p.text(f.pos(56.0, 54.0), Align2::LEFT_CENTER, "Calculadora Financeira", f.font(15.0), color::MUTED);
    if !power {
        p.text(f.pos(FACE.x - 56.0, 150.0), Align2::RIGHT_CENTER, "desligada", f.font(22.0), color::FAINT);
        return;
    }

    let state = calc.display();
    // Pilha: T, Z e Y em cinza, X grande embaixo.
    let rows = [("T", calc.t(), 86.0), ("Z", calc.z(), 108.0), ("Y", calc.y(), 130.0)];
    for (name, value, y) in rows {
        let text = format_number(value, calc.mode, calc.comma_decimal);
        p.text(f.pos(FACE.x - 56.0, y), Align2::RIGHT_CENTER, text, f.font(17.0), color::MUTED);
        p.text(f.pos(FACE.x - 300.0, y), Align2::LEFT_CENTER, name, f.font(13.0), color::FAINT);
    }
    let blink_off = state.blinking && (p.ctx().input(|i| i.time) * 2.0) as i64 % 2 == 1;
    if state.blinking {
        p.ctx().request_repaint_after(std::time::Duration::from_millis(250));
    }
    if !blink_off {
        let ink = if state.error { color::ERROR } else { color::TEXT };
        p.text(f.pos(FACE.x - 54.0, 166.0), Align2::RIGHT_CENTER, &state.text, f.font(46.0), ink);
    }

    // Indicadores como etiquetas arredondadas.
    let a = state.annunciators;
    let chips = [
        ("f", a.f, color::AMBER),
        ("g", a.g, color::SKY),
        ("BEGIN", a.begin, color::TEXT),
        ("D.MY", a.dmy, color::TEXT),
        ("C", a.compound, color::TEXT),
    ];
    let mut x = 56.0;
    for (label, on, accent) in chips {
        if !on {
            continue;
        }
        let w = 18.0 + 9.0 * label.chars().count() as f32;
        let r = f.rect(x, 156.0, x + w, 178.0);
        p.rect_filled(r, f.radius(11.0), accent.gamma_multiply(0.18));
        p.rect_stroke(r, f.radius(11.0), Stroke::new(f.len(1.0), accent.gamma_multiply(0.7)), StrokeKind::Inside);
        p.text(r.center(), Align2::CENTER_CENTER, label, f.font(12.5), accent);
        x += w + 8.0;
    }
}

pub fn draw_toggle(p: &Painter, f: Frame, hovered: bool) {
    let (x0, y0, x1, y1) = TOGGLE;
    let r = f.rect(x0, y0, x1, y1);
    let fill = if hovered { color::KEY_DIGIT } else { color::KEY };
    p.rect_filled(r, f.radius(14.0), fill);
    p.text(r.center(), Align2::CENTER_CENTER, "Visual clássico", f.font(13.0), color::MUTED);
}

pub fn draw_clear_bracket(p: &Painter, f: Frame) {
    let (bx0, by) = (KEY_X0 + KEY_PITCH_X + 6.0, KEY_ROWS_Y[2] - 30.0);
    let bx1 = KEY_X0 + KEY_PITCH_X * 5.0 + KEY_W - 6.0;
    let mid = (bx0 + bx1) / 2.0;
    let stroke = Stroke::new(f.len(1.0), color::AMBER.gamma_multiply(0.5));
    p.line_segment([f.pos(bx0, by), f.pos(mid - 32.0, by)], stroke);
    p.line_segment([f.pos(mid + 32.0, by), f.pos(bx1, by)], stroke);
    p.text(f.pos(mid, by), Align2::CENTER_CENTER, "CLEAR", f.font(11.0), color::AMBER.gamma_multiply(0.8));
}

pub fn draw_key(p: &Painter, f: Frame, key: Key, (x0, y0, x1, y1): (f32, f32, f32, f32), hovered: bool, pressed: bool) {
    let labels = key.labels();
    let is_op = matches!(key, Key::Add | Key::Sub | Key::Mul | Key::Div);
    let (fill, ink) = match key {
        Key::F => (color::AMBER, color::DARK_TEXT),
        Key::G => (color::SKY, color::DARK_TEXT),
        Key::Enter => (color::INDIGO, color::TEXT),
        _ if key.digit().is_some() || key == Key::Dot => (color::KEY_DIGIT, color::TEXT),
        _ if is_op => (color::KEY_OP, color::OP_TEXT),
        _ => (color::KEY, color::TEXT),
    };
    let fill = if pressed {
        fill.gamma_multiply(0.75)
    } else if hovered {
        lighten(fill, 0.12)
    } else {
        fill
    };

    if !labels.gold.is_empty() {
        p.text(f.pos((x0 + x1) / 2.0, y0 - 12.0), Align2::CENTER_CENTER, labels.gold, f.font(12.0), color::AMBER);
    }
    let inset = if pressed { 1.5 } else { 0.0 };
    let body = f.rect(x0 + inset, y0 + inset, x1 - inset, y1 - inset);
    p.rect_filled(body, f.radius(14.0), fill);

    let cx = (x0 + x1) / 2.0;
    let has_blue = !labels.blue.is_empty();
    let primary_y = if has_blue { y0 + (y1 - y0) * 0.40 } else { (y0 + y1) / 2.0 };
    let size = match labels.primary.chars().count() {
        _ if key.digit().is_some() => 24.0,
        1 if !labels.primary.chars().all(char::is_alphabetic) => 24.0,
        n if n > 3 => 15.0,
        _ => 18.0,
    };
    p.text(f.pos(cx, primary_y), Align2::CENTER_CENTER, labels.primary, f.font(size), ink);
    if has_blue {
        let blue = if matches!(key, Key::F | Key::G) { ink } else { color::SKY };
        p.text(f.pos(cx, y1 - 11.0), Align2::CENTER_CENTER, labels.blue, f.font(11.5), blue);
    }
}

fn lighten(c: Color32, amount: f32) -> Color32 {
    let mix = |v: u8| (v as f32 + (255.0 - v as f32) * amount) as u8;
    Color32::from_rgb(mix(c.r()), mix(c.g()), mix(c.b()))
}
