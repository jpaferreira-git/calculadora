//! Visor de cristal líquido com dígitos de 7 segmentos.

use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

use calc_core::Annunciators;

/// Uma posição do visor: um caractere e a marca decimal que vem depois dele.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cell {
    pub ch: char,
    pub mark: Mark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    None,
    Dot,
    Comma,
}

pub const DIGIT_CELLS: usize = 10;

/// Divide o texto do visor em sinal + 10 posições. A primeira parte do texto
/// fica alinhada à esquerda e a última (expoente ou dia da semana), à direita.
pub fn layout(text: &str) -> (bool, [Cell; DIGIT_CELLS]) {
    let blank = Cell { ch: ' ', mark: Mark::None };
    let mut cells = [blank; DIGIT_CELLS];
    let (negative, rest) = match text.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, text),
    };
    let (left, right) = match rest.find(' ') {
        Some(k) => (&rest[..k], rest[k..].trim_start()),
        None => (rest, ""),
    };

    let to_cells = |s: &str| {
        let mut out: Vec<Cell> = Vec::new();
        for c in s.chars() {
            match c {
                '.' | ',' => {
                    let mark = if c == '.' { Mark::Dot } else { Mark::Comma };
                    match out.last_mut() {
                        Some(last) if last.mark == Mark::None => last.mark = mark,
                        _ => out.push(Cell { ch: ' ', mark }),
                    }
                }
                _ => out.push(Cell { ch: c, mark: Mark::None }),
            }
        }
        out
    };

    let left_cells = to_cells(left);
    let right_cells = to_cells(right);
    for (k, c) in left_cells.into_iter().take(DIGIT_CELLS).enumerate() {
        cells[k] = c;
    }
    let start = DIGIT_CELLS.saturating_sub(right_cells.len());
    for (k, c) in right_cells.into_iter().enumerate() {
        if start + k < DIGIT_CELLS {
            cells[start + k] = c;
        }
    }
    (negative, cells)
}

/// Segmentos acesos para cada caractere: a, b, c, d, e, f, g.
fn segments(c: char) -> [bool; 7] {
    let bits: u8 = match c {
        '0' => 0b0111111,
        '1' => 0b0000110,
        '2' => 0b1011011,
        '3' => 0b1001111,
        '4' => 0b1100110,
        '5' => 0b1101101,
        '6' => 0b1111101,
        '7' => 0b0000111,
        '8' => 0b1111111,
        '9' => 0b1101111,
        '-' => 0b1000000,
        'E' => 0b1111001,
        'r' => 0b1010000,
        'o' => 0b1011100,
        'P' => 0b1110011,
        'C' => 0b0111001,
        _ => 0,
    };
    let mut s = [false; 7];
    for (k, seg) in s.iter_mut().enumerate() {
        *seg = bits & (1 << k) != 0;
    }
    s
}

pub struct LcdStyle {
    pub ink: Color32,
}

/// Desenha um dígito de 7 segmentos levemente inclinado dentro de `r`.
fn draw_digit(p: &Painter, r: Rect, c: char, style: &LcdStyle) {
    let on = segments(c);
    let w = r.width();
    let h = r.height();
    let t = w * 0.16; // espessura
    let gap = t * 0.12;
    let slant = w * 0.12;
    let skew = |pt: Pos2| {
        // inclina para a direita conforme sobe
        let frac = (r.bottom() - pt.y) / h;
        pos2(pt.x + slant * frac, pt.y)
    };
    let (x0, x1) = (r.left(), r.right() - slant);
    let (y0, ym, y1) = (r.top(), r.center().y, r.bottom());

    let horizontal = |y: f32| -> Vec<Pos2> {
        vec![
            pos2(x0 + gap, y),
            pos2(x0 + t / 2.0 + gap, y - t / 2.0),
            pos2(x1 - t / 2.0 - gap, y - t / 2.0),
            pos2(x1 - gap, y),
            pos2(x1 - t / 2.0 - gap, y + t / 2.0),
            pos2(x0 + t / 2.0 + gap, y + t / 2.0),
        ]
    };
    let vertical = |x: f32, ya: f32, yb: f32| -> Vec<Pos2> {
        vec![
            pos2(x, ya + gap),
            pos2(x + t / 2.0, ya + t / 2.0 + gap),
            pos2(x + t / 2.0, yb - t / 2.0 - gap),
            pos2(x, yb - gap),
            pos2(x - t / 2.0, yb - t / 2.0 - gap),
            pos2(x - t / 2.0, ya + t / 2.0 + gap),
        ]
    };
    let (yt, yb2) = (y0 + t / 2.0, y1 - t / 2.0);
    let (xl, xr) = (x0 + t / 2.0, x1 - t / 2.0);
    let shapes = [
        horizontal(yt),       // a
        vertical(xr, yt, ym), // b
        vertical(xr, ym, yb2), // c
        horizontal(yb2),      // d
        vertical(xl, ym, yb2), // e
        vertical(xl, yt, ym), // f
        horizontal(ym),       // g
    ];
    for (k, pts) in shapes.into_iter().enumerate() {
        if on[k] {
            let pts: Vec<Pos2> = pts.into_iter().map(skew).collect();
            p.add(Shape::convex_polygon(pts, style.ink, Stroke::NONE));
        }
    }
}

/// Desenha o conteúdo do visor dentro de `area` (o vidro do LCD).
pub fn draw(p: &Painter, area: Rect, text: &str, ann: Annunciators, style: &LcdStyle, scale: f32) {
    let (negative, cells) = layout(text);
    let digit_h = area.height() * 0.56;
    let digit_w = digit_h * 0.52;
    let pitch = area.width() * 0.083;
    let sign_w = pitch * 0.7;
    let total = sign_w + pitch * DIGIT_CELLS as f32;
    let left = area.center().x - total / 2.0;
    let top = area.top() + area.height() * 0.16;

    if negative {
        let y = top + digit_h / 2.0;
        let x = left + sign_w * 0.15;
        let t = digit_w * 0.16;
        p.rect_filled(Rect::from_min_size(pos2(x, y - t / 2.0), vec2(sign_w * 0.6, t)), 0.0, style.ink);
    }
    for (k, cell) in cells.iter().enumerate() {
        let x = left + sign_w + pitch * k as f32;
        let r = Rect::from_min_size(pos2(x, top), vec2(digit_w, digit_h));
        draw_digit(p, r, cell.ch, style);
        if cell.mark != Mark::None {
            let d = digit_w * 0.17;
            let cx = x + digit_w + (pitch - digit_w) * 0.35;
            let cy = top + digit_h - d / 2.0;
            p.rect_filled(Rect::from_center_size(pos2(cx, cy), vec2(d, d)), 0.0, style.ink);
            if cell.mark == Mark::Comma {
                p.add(Shape::convex_polygon(
                    vec![pos2(cx + d / 2.0, cy + d / 2.0), pos2(cx - d / 2.0, cy + d / 2.0), pos2(cx - d * 1.1, cy + d * 1.9)],
                    style.ink,
                    Stroke::NONE,
                ));
            }
        }
    }

    // Indicadores na linha de baixo.
    let font = FontId::proportional(12.5 * scale);
    let y = area.bottom() - area.height() * 0.13;
    let items = [
        (0.20, "f", ann.f),
        (0.27, "g", ann.g),
        (0.38, "BEGIN", ann.begin),
        (0.62, "D.MY", ann.dmy),
        (0.71, "C", ann.compound),
    ];
    for (fx, label, on) in items {
        if on {
            p.text(pos2(area.left() + area.width() * fx, y), Align2::CENTER_CENTER, label, font.clone(), style.ink);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chars(cells: &[Cell]) -> String {
        cells.iter().map(|c| c.ch).collect()
    }

    #[test]
    fn numero_simples() {
        let (neg, cells) = layout("-1,234.57");
        assert!(neg);
        assert_eq!(chars(&cells), "123457    ");
        assert_eq!(cells[0].mark, Mark::Comma);
        assert_eq!(cells[3].mark, Mark::Dot);
    }

    #[test]
    fn notacao_cientifica_tem_expoente_a_direita() {
        let (_, cells) = layout("1.234560 -05");
        assert_eq!(chars(&cells), "1234560-05");
        let (_, cells) = layout("1.234560  05");
        assert_eq!(chars(&cells), "1234560 05");
    }

    #[test]
    fn data_com_dia_da_semana() {
        let (_, cells) = layout("10.12.2004  2");
        assert_eq!(chars(&cells), "10122004 2");
    }

    #[test]
    fn mensagem_de_erro() {
        let (_, cells) = layout("Error 5");
        assert_eq!(chars(&cells), "Error    5");
    }
}
