//! Formatação do visor de 10 dígitos.

use serde::{Deserialize, Serialize};

use crate::number::{self, MAX};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayMode {
    /// Número fixo de casas decimais (f 0 a f 9).
    Fix(u8),
    /// Notação científica (f .).
    Sci,
}

impl Default for DisplayMode {
    fn default() -> Self {
        DisplayMode::Fix(2)
    }
}

/// Separadores: a 12c usa ponto decimal e vírgula de milhar, e pode trocar
/// (ON + .) para vírgula decimal e ponto de milhar, como no Brasil.
fn separators(comma_decimal: bool) -> (char, char) {
    if comma_decimal { (',', '.') } else { ('.', ',') }
}

fn group(int_digits: &str, thousands: char) -> String {
    let mut out = String::new();
    let len = int_digits.len();
    for (k, c) in int_digits.chars().enumerate() {
        if k > 0 && (len - k).is_multiple_of(3) {
            out.push(thousands);
        }
        out.push(c);
    }
    out
}

/// Mantissa e expoente em base 10 com `digits` dígitos significativos.
fn sci_parts(x: f64, digits: usize) -> (String, i32) {
    let s = format!("{:.*e}", digits - 1, x.abs());
    let (m, e) = s.split_once('e').unwrap();
    (m.replace('.', ""), e.parse().unwrap())
}

/// Formata em notação científica: mantissa com 7 dígitos e expoente de 2.
pub fn format_sci(x: f64, comma_decimal: bool) -> String {
    let (dec, _) = separators(comma_decimal);
    let sign = if x < 0.0 { "-" } else { "" };
    if x == 0.0 {
        return format!("0{dec}000000  00");
    }
    let (m, e) = sci_parts(x, 7);
    let exp_sign = if e < 0 { '-' } else { ' ' };
    format!("{sign}{}{dec}{} {exp_sign}{:02}", &m[..1], &m[1..], e.abs())
}

/// Formata um número para o visor no modo indicado.
pub fn format_number(x: f64, mode: DisplayMode, comma_decimal: bool) -> String {
    let (dec, thousands) = separators(comma_decimal);
    if x.abs() >= MAX {
        return format_sci(x, comma_decimal);
    }
    let places = match mode {
        DisplayMode::Sci => return format_sci(x, comma_decimal),
        DisplayMode::Fix(p) => p as usize,
    };
    if x.abs() >= 1e10 {
        return format_sci(x, comma_decimal);
    }
    let int_len = if x.abs() < 1.0 { 1 } else { (x.abs().log10().floor() as usize) + 1 };
    let mut decimals = places.min(10usize.saturating_sub(int_len));
    let mut rounded = number::round_decimals(x.abs(), decimals as u32);
    // O arredondamento pode ganhar um dígito (9,999 → 10,00).
    if rounded >= 10f64.powi(int_len as i32) && int_len < 10 {
        decimals = places.min(10 - (int_len + 1));
        rounded = number::round_decimals(x.abs(), decimals as u32);
    }
    if rounded >= 1e10 {
        return format_sci(x, comma_decimal);
    }
    if rounded == 0.0 && x != 0.0 {
        // Pequeno demais para o modo FIX atual.
        return format_sci(x, comma_decimal);
    }
    let text = format!("{:.*}", decimals, rounded);
    let (int_part, frac_part) = text.split_once('.').unwrap_or((&text, ""));
    let sign = if x < 0.0 && rounded != 0.0 { "-" } else { "" };
    format!("{sign}{}{dec}{frac_part}", group(int_part, thousands))
}

/// Os 10 dígitos da mantissa (mostrados ao segurar f PREFIX).
pub fn mantissa(x: f64) -> String {
    if x == 0.0 {
        return "0000000000".into();
    }
    sci_parts(x, 10).0
}

/// Indicadores do visor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Annunciators {
    pub f: bool,
    pub g: bool,
    pub begin: bool,
    pub dmy: bool,
    pub compound: bool,
}

/// O que o visor deve mostrar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayState {
    pub text: String,
    pub annunciators: Annunciators,
    /// O visor pisca (estouro de faixa).
    pub blinking: bool,
    /// O texto é uma mensagem de erro.
    pub error: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fix(x: f64, p: u8) -> String {
        format_number(x, DisplayMode::Fix(p), false)
    }

    #[test]
    fn modo_fix() {
        assert_eq!(fix(0.0, 2), "0.00");
        assert_eq!(fix(1234.567, 2), "1,234.57");
        assert_eq!(fix(-599.5505251, 2), "-599.55");
        assert_eq!(fix(1234567.0, 4), "1,234,567.000");
        assert_eq!(fix(1234567890.0, 2), "1,234,567,890.");
        assert_eq!(fix(9.999, 2), "10.00");
        assert_eq!(fix(-0.001, 2), "-1.000000 -03");
    }

    #[test]
    fn virgula_decimal() {
        assert_eq!(format_number(1234.5, DisplayMode::Fix(2), true), "1.234,50");
    }

    #[test]
    fn cientifica() {
        assert_eq!(format_sci(123456.0, false), "1.234560  05");
        assert_eq!(format_sci(-0.000123, false), "-1.230000 -04");
        assert_eq!(fix(12345678901.0, 2), "1.234568  10");
    }

    #[test]
    fn mantissa_completa() {
        assert_eq!(mantissa(1.0 / 3.0), "3333333333");
        assert_eq!(mantissa(-599.5505251), "5995505251");
    }
}
