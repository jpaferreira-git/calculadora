//! Títulos (PRICE e YTM), como na 12c: cupons semestrais, base
//! real/real, valor de resgate 100. Preço sem juros acumulados.

use crate::dates::{self, Date};
use crate::error::{CalcError, CalcResult};

struct Schedule {
    /// Cupons restantes até o vencimento (inclusive).
    n: i32,
    /// Dias do último cupom até a liquidação.
    a: f64,
    /// Dias da liquidação até o próximo cupom.
    dsc: f64,
    /// Dias do período de cupom em que a liquidação cai.
    e: f64,
}

fn schedule(settlement: Date, maturity: Date) -> CalcResult<Schedule> {
    if settlement >= maturity {
        return Err(CalcError::Calendar);
    }
    let eom = maturity.is_end_of_month();
    let mut k = 1;
    let mut next = maturity;
    loop {
        let prev = maturity.add_months(-6 * k, eom);
        if prev <= settlement {
            let a = dates::actual_days(prev, settlement) as f64;
            let dsc = dates::actual_days(settlement, next) as f64;
            let e = dates::actual_days(prev, next) as f64;
            return Ok(Schedule { n: k, a, dsc, e });
        }
        next = prev;
        k += 1;
    }
}

/// Retorna (preço, juros acumulados) por 100 de valor de face.
/// `yield_pct` e `coupon_pct` são taxas anuais em porcentagem.
pub fn price(yield_pct: f64, coupon_pct: f64, settlement: Date, maturity: Date) -> CalcResult<(f64, f64)> {
    let s = schedule(settlement, maturity)?;
    let y = yield_pct / 100.0 / 2.0;
    let c = coupon_pct / 2.0;
    if y <= -1.0 {
        return Err(CalcError::Financial);
    }
    let accrued = s.a / s.e * c;
    let p = if s.n == 1 {
        (100.0 + c) / (1.0 + s.dsc / s.e * y) - accrued
    } else {
        let frac = s.dsc / s.e;
        let disc = |t: f64| (-t * y.ln_1p()).exp();
        let coupons: f64 = (1..=s.n).map(|k| c * disc(k as f64 - 1.0 + frac)).sum();
        coupons + 100.0 * disc(s.n as f64 - 1.0 + frac) - accrued
    };
    if !p.is_finite() {
        return Err(CalcError::Financial);
    }
    Ok((p, accrued))
}

/// Rendimento anual (em %) para um preço sem juros acumulados.
pub fn yield_to_maturity(price_value: f64, coupon_pct: f64, settlement: Date, maturity: Date) -> CalcResult<f64> {
    schedule(settlement, maturity)?;
    if price_value <= 0.0 {
        return Err(CalcError::Financial);
    }
    // O preço cai quando o rendimento sobe: bisseção entre -99% e 10000%.
    let f = |y: f64| price(y, coupon_pct, settlement, maturity).map(|(p, _)| p - price_value).unwrap_or(f64::NAN);
    let (mut lo, mut hi) = (-99.0, 10_000.0);
    let (flo, fhi) = (f(lo), f(hi));
    if !(flo > 0.0 && fhi < 0.0) {
        return Err(CalcError::Financial);
    }
    for _ in 0..200 {
        let mid = 0.5 * (lo + hi);
        if mid == lo || mid == hi {
            break;
        }
        if f(mid) > 0.0 { lo = mid } else { hi = mid }
    }
    Ok(0.5 * (lo + hi))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> Date {
        Date::new(y, m, day).unwrap()
    }

    #[test]
    fn ao_par_na_data_do_cupom() {
        let (p, ai) = price(6.0, 6.0, d(2020, 6, 15), d(2030, 6, 15)).unwrap();
        assert!((p - 100.0).abs() < 1e-9, "{p}");
        assert_eq!(ai, 0.0);
    }

    #[test]
    fn juros_acumulados() {
        // Liquidação no meio de um período de cupom de 6%.
        let (_, ai) = price(6.0, 6.0, d(2020, 9, 15), d(2030, 6, 15)).unwrap();
        let expected = 92.0 / 183.0 * 3.0;
        assert!((ai - expected).abs() < 1e-9, "{ai}");
    }

    #[test]
    fn ytm_inverte_price() {
        let (s, m) = (d(2004, 4, 28), d(2018, 6, 4));
        let (p, _) = price(4.75, 6.75, s, m).unwrap();
        let y = yield_to_maturity(p, 6.75, s, m).unwrap();
        assert!((y - 4.75).abs() < 1e-8, "{y}");
    }

    #[test]
    fn ultimo_periodo() {
        let (p, _) = price(5.0, 6.0, d(2029, 12, 15), d(2030, 6, 15)).unwrap();
        let expected = (100.0 + 3.0) / (1.0 + 182.0 / 182.0 * 0.025);
        assert!((p - expected).abs() < 1e-9, "{p}");
    }

    #[test]
    fn datas_invertidas() {
        assert!(price(5.0, 5.0, d(2030, 1, 1), d(2020, 1, 1)).is_err());
    }
}
