//! Ícone da janela, desenhado em código: corpo escuro, faixa dourada e visor.

use eframe::egui::IconData;

const SIZE: u32 = 64;

pub fn icon() -> IconData {
    let mut rgba = vec![0u8; (SIZE * SIZE * 4) as usize];
    let s = SIZE as f32;
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let color = if !inside_rounded(fx, fy, 2.0, 2.0, s - 2.0, s - 2.0, 10.0) {
                [0, 0, 0, 0]
            } else if inside_rounded(fx, fy, 9.0, 10.0, s - 9.0, 28.0, 3.0) {
                [0xae, 0xb4, 0x99, 0xff] // visor
            } else if fy < 34.0 {
                [0xbf, 0xae, 0x80, 0xff] // metal
            } else if is_key(fx, fy) {
                if fx < 22.0 && fy > 50.0 { [0xe3, 0xa3, 0x3a, 0xff] } else { [0x55, 0x55, 0x55, 0xff] }
            } else {
                [0x29, 0x24, 0x1f, 0xff] // teclado
            };
            let k = ((y * SIZE + x) * 4) as usize;
            rgba[k..k + 4].copy_from_slice(&color);
        }
    }
    // Dígitos no visor: três barrinhas escuras.
    for (x0, x1) in [(14, 22), (26, 34), (38, 46)] {
        for y in 18..21 {
            for x in x0..x1 {
                let k = ((y * SIZE + x) * 4) as usize;
                rgba[k..k + 4].copy_from_slice(&[0x23, 0x26, 0x1e, 0xff]);
            }
        }
    }
    IconData { rgba, width: SIZE, height: SIZE }
}

fn is_key(x: f32, y: f32) -> bool {
    let in_col = (0..4).any(|c| {
        let x0 = 9.0 + c as f32 * 12.0;
        x >= x0 && x < x0 + 9.0
    });
    let in_row = (0..2).any(|r| {
        let y0 = 39.0 + r as f32 * 12.0;
        y >= y0 && y < y0 + 8.0
    });
    in_col && in_row
}

#[allow(clippy::too_many_arguments)]
fn inside_rounded(x: f32, y: f32, x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> bool {
    if x < x0 || x > x1 || y < y0 || y > y1 {
        return false;
    }
    let cx = x.clamp(x0 + r, x1 - r);
    let cy = y.clamp(y0 + r, y1 - r);
    (x - cx).powi(2) + (y - cy).powi(2) <= r * r
}
