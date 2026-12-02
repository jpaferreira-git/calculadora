//! Funções de calendário: DATE, ΔDYS e auxiliares usados por PRICE/YTM.
//! As datas são digitadas como números: M.DDAAAA (M.DY) ou D.MMAAAA (D.MY).

use crate::error::{CalcError, CalcResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

/// Primeira e última datas aceitas pela 12c.
pub const FIRST: Date = Date { year: 1582, month: 10, day: 15 };
pub const LAST: Date = Date { year: 4046, month: 11, day: 25 };

pub fn is_leap(y: i32) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

pub fn days_in_month(y: i32, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(y) => 29,
        _ => 28,
    }
}

impl Date {
    pub fn new(year: i32, month: u32, day: u32) -> CalcResult<Date> {
        if !(1..=12).contains(&month) || day == 0 || day > days_in_month(year, month) {
            return Err(CalcError::Calendar);
        }
        let d = Date { year, month, day };
        if d < FIRST || d > LAST {
            return Err(CalcError::Calendar);
        }
        Ok(d)
    }

    /// Número de dias desde 1970-01-01 (algoritmo de Howard Hinnant).
    pub fn to_days(self) -> i64 {
        let y = self.year as i64 - if self.month <= 2 { 1 } else { 0 };
        let era = if y >= 0 { y } else { y - 399 } / 400;
        let yoe = y - era * 400;
        let m = self.month as i64;
        let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + self.day as i64 - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }

    pub fn from_days(z: i64) -> Date {
        let z = z + 719468;
        let era = if z >= 0 { z } else { z - 146096 } / 146097;
        let doe = z - era * 146097;
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        Date { year: (y + if m <= 2 { 1 } else { 0 }) as i32, month: m, day: d }
    }

    /// Dia da semana como na 12c: 1 = segunda ... 7 = domingo.
    pub fn weekday(self) -> u32 {
        // 1970-01-01 foi uma quinta-feira (4).
        ((self.to_days() + 3).rem_euclid(7) + 1) as u32
    }

    /// Lê uma data no formato da calculadora.
    pub fn from_number(v: f64, dmy: bool) -> CalcResult<Date> {
        if !(v > 0.0) || v >= 100.0 {
            return Err(CalcError::Calendar);
        }
        let scaled = (v * 1e6).round() as i64;
        let first = (scaled / 1_000_000) as u32;
        let rest = scaled % 1_000_000;
        let second = (rest / 10_000) as u32;
        let year = (rest % 10_000) as i32;
        let (month, day) = if dmy { (second, first) } else { (first, second) };
        Date::new(year, month, day)
    }

    pub fn to_number(self, dmy: bool) -> f64 {
        let (a, b) = if dmy { (self.day, self.month) } else { (self.month, self.day) };
        crate::number::round10(a as f64 + (b as f64 * 10_000.0 + self.year as f64) / 1e6)
    }

    /// Texto exibido no visor após DATE, com o dia da semana à direita.
    pub fn display_text(self, dmy: bool, comma_decimal: bool) -> String {
        let (a, b) = if dmy { (self.day, self.month) } else { (self.month, self.day) };
        let sep = if comma_decimal { ',' } else { '.' };
        format!("{a}{sep}{b:02}{sep}{:04}  {}", self.year, self.weekday())
    }

    pub fn add_days(self, days: i64) -> CalcResult<Date> {
        let d = Date::from_days(self.to_days() + days);
        if d < FIRST || d > LAST {
            return Err(CalcError::Calendar);
        }
        Ok(d)
    }

    pub fn is_end_of_month(self) -> bool {
        self.day == days_in_month(self.year, self.month)
    }

    /// Soma meses mantendo o dia (limitado ao fim do mês). Se `eom` for
    /// verdadeiro, o resultado fica sempre no último dia do mês.
    pub fn add_months(self, months: i32, eom: bool) -> Date {
        let total = self.year * 12 + (self.month as i32 - 1) + months;
        let year = total.div_euclid(12);
        let month = (total.rem_euclid(12) + 1) as u32;
        let dim = days_in_month(year, month);
        let day = if eom { dim } else { self.day.min(dim) };
        Date { year, month, day }
    }
}

/// Dias corridos entre duas datas.
pub fn actual_days(d1: Date, d2: Date) -> i64 {
    d2.to_days() - d1.to_days()
}

/// Dias pela convenção 30/360 usada pela 12c.
pub fn days_30_360(d1: Date, d2: Date) -> i64 {
    let mut a = d1.day as i64;
    let mut b = d2.day as i64;
    if a == 31 {
        a = 30;
    }
    if b == 31 && a == 30 {
        b = 30;
    }
    (d2.year as i64 - d1.year as i64) * 360 + (d2.month as i64 - d1.month as i64) * 30 + (b - a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_e_volta() {
        let d = Date::from_number(6.142004, false).unwrap();
        assert_eq!(d, Date { year: 2004, month: 6, day: 14 });
        assert_eq!(d.to_number(false), 6.142004);
        let d2 = Date::from_number(14.062004, true).unwrap();
        assert_eq!(d, d2);
        assert_eq!(Date::from_days(d.to_days()), d);
    }

    #[test]
    fn dia_da_semana() {
        // 2 de dezembro de 2026 é uma quarta-feira.
        assert_eq!(Date::new(2026, 12, 2).unwrap().weekday(), 3);
        // 15 de outubro de 1582 foi uma sexta-feira.
        assert_eq!(FIRST.weekday(), 5);
    }

    #[test]
    fn datas_invalidas() {
        assert!(Date::from_number(2.302024, false).is_err());
        assert!(Date::from_number(13.012024, false).is_err());
        assert!(Date::from_number(10.141582, false).is_err());
        assert!(Date::from_number(2.292024, false).is_ok());
        assert!(Date::from_number(2.292023, false).is_err());
    }

    #[test]
    fn trinta_trezentos_e_sessenta() {
        let a = Date::new(2003, 6, 3).unwrap();
        let b = Date::new(2004, 10, 14).unwrap();
        assert_eq!(actual_days(a, b), 499);
        assert_eq!(days_30_360(a, b), 491);
    }
}
