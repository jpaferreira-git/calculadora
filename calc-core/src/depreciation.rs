//! Depreciação: SL (linear), SOYD (soma dos dígitos) e DB (saldo decrescente).
//! Entradas como na 12c: PV = custo, FV = valor residual, n = vida útil,
//! i = fator do saldo decrescente (em %), e o ano desejado no visor.

use crate::error::{CalcError, CalcResult};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Method {
    StraightLine,
    SumOfYearsDigits,
    DecliningBalance,
}

/// Resultado: (depreciação do ano, valor ainda depreciável no fim do ano).
pub fn depreciate(method: Method, cost: f64, salvage: f64, life: f64, factor: f64, year: f64) -> CalcResult<(f64, f64)> {
    if life <= 0.0 || year < 0.0 || year.fract() != 0.0 || life.fract() != 0.0 {
        return Err(CalcError::Financial);
    }
    let base = cost - salvage;
    let y = year as u64;
    let l = life as u64;
    if y > l {
        return Ok((0.0, 0.0));
    }
    let (dep, remaining) = match method {
        Method::StraightLine => {
            let d = base / life;
            let d_y = if y == 0 { 0.0 } else { d };
            (d_y, base - d * year)
        }
        Method::SumOfYearsDigits => {
            let sum = life * (life + 1.0) / 2.0;
            let d = |k: u64| base * (l - k + 1) as f64 / sum;
            let total: f64 = (1..=y).map(d).sum();
            (if y == 0 { 0.0 } else { d(y) }, base - total)
        }
        Method::DecliningBalance => {
            if factor <= 0.0 {
                return Err(CalcError::Financial);
            }
            let rate = factor / 100.0 / life;
            let mut book = cost;
            let mut d = 0.0;
            for _ in 0..y {
                d = (book * rate).min(book - salvage).max(0.0);
                book -= d;
            }
            (d, book - salvage)
        }
    };
    Ok((dep, remaining))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear() {
        let (d, r) = depreciate(Method::StraightLine, 10_000.0, 500.0, 5.0, 0.0, 2.0).unwrap();
        assert_eq!(d, 1900.0);
        assert_eq!(r, 5700.0);
    }

    #[test]
    fn soma_dos_digitos() {
        let (d, r) = depreciate(Method::SumOfYearsDigits, 10_000.0, 500.0, 5.0, 0.0, 1.0).unwrap();
        assert!((d - 9500.0 * 5.0 / 15.0).abs() < 1e-9);
        assert!((r - 9500.0 * 10.0 / 15.0).abs() < 1e-9);
    }

    #[test]
    fn saldo_decrescente() {
        // Fator 200% (dobro da linear) em 5 anos: taxa de 40% ao ano.
        let (d, r) = depreciate(Method::DecliningBalance, 10_000.0, 500.0, 5.0, 200.0, 2.0).unwrap();
        assert!((d - 2400.0).abs() < 1e-9);
        assert!((r - (3600.0 - 500.0)).abs() < 1e-9);
        // Não deprecia abaixo do valor residual.
        let (_, r5) = depreciate(Method::DecliningBalance, 10_000.0, 1500.0, 5.0, 200.0, 5.0).unwrap();
        assert!(r5 >= 0.0);
    }

    #[test]
    fn ano_invalido() {
        assert!(depreciate(Method::StraightLine, 1.0, 0.0, 5.0, 0.0, 1.5).is_err());
    }
}
