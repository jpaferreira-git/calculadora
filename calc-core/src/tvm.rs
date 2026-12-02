//! Valor do dinheiro no tempo (n, i, PV, PMT, FV).
//!
//! Equação usada pela 12c, com i em fração e S = 1 em BEGIN, 0 em END:
//!
//! ```text
//! PV·A + (1 + i·S)·PMT·[1 − (1+i)^−k]/i + FV·(1+i)^−k = 0
//! ```
//!
//! onde k é a parte inteira de n e A trata o período fracionário:
//! A = 1 + i·f (juros simples, padrão) ou (1+i)^f (com o indicador C ligado).

use crate::error::{CalcError, CalcResult};
use crate::solver;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Tvm {
    pub n: f64,
    /// Taxa por período, em porcentagem (como digitada na calculadora).
    pub i: f64,
    pub pv: f64,
    pub pmt: f64,
    pub fv: f64,
    pub begin: bool,
    /// Juros compostos no período fracionário (indicador C).
    pub compound: bool,
}

/// Coeficientes (a_pv, a_pmt, a_fv) da equação para uma taxa `r` em fração.
fn coefficients(n: f64, r: f64, begin: bool, compound: bool) -> (f64, f64, f64) {
    let k = n.trunc();
    let f = n - k;
    if r == 0.0 {
        return (1.0, k, 1.0);
    }
    let odd = if f == 0.0 {
        1.0
    } else if compound {
        (f * r.ln_1p()).exp()
    } else {
        1.0 + r * f
    };
    let l = r.ln_1p();
    let v = (-k * l).exp(); // (1+r)^-k
    let annuity = -(-k * l).exp_m1() / r; // [1 − (1+r)^−k] / r
    let s = if begin { 1.0 } else { 0.0 };
    (odd, (1.0 + r * s) * annuity, v)
}

impl Tvm {
    fn rate(&self) -> CalcResult<f64> {
        let r = self.i / 100.0;
        if r <= -1.0 {
            return Err(CalcError::Financial);
        }
        Ok(r)
    }

    fn coeffs(&self) -> CalcResult<(f64, f64, f64)> {
        Ok(coefficients(self.n, self.rate()?, self.begin, self.compound))
    }

    fn finite(x: f64) -> CalcResult<f64> {
        if x.is_finite() { Ok(x) } else { Err(CalcError::Financial) }
    }

    pub fn solve_pv(&self) -> CalcResult<f64> {
        let (a, b, c) = self.coeffs()?;
        Self::finite(-(b * self.pmt + c * self.fv) / a)
    }

    pub fn solve_pmt(&self) -> CalcResult<f64> {
        let (a, b, c) = self.coeffs()?;
        if b == 0.0 {
            return Err(CalcError::Financial);
        }
        Self::finite(-(a * self.pv + c * self.fv) / b)
    }

    pub fn solve_fv(&self) -> CalcResult<f64> {
        let (a, b, c) = self.coeffs()?;
        Self::finite(-(a * self.pv + b * self.pmt) / c)
    }

    /// Calcula n. Como a 12c, arredonda para o próximo inteiro
    /// (exceto quando a parte fracionária é menor que 0,005).
    pub fn solve_n(&self) -> CalcResult<f64> {
        let r = self.rate()?;
        let n = if r == 0.0 {
            if self.pmt == 0.0 {
                return Err(CalcError::Financial);
            }
            -(self.pv + self.fv) / self.pmt
        } else {
            let s = if self.begin { 1.0 } else { 0.0 };
            let a = self.pmt * (1.0 + r * s) / r;
            let v = (self.pv + a) / (a - self.fv);
            if !(v > 0.0) || !v.is_finite() {
                return Err(CalcError::Financial);
            }
            -v.ln() / r.ln_1p()
        };
        if !n.is_finite() || n <= 0.0 {
            return Err(CalcError::Financial);
        }
        let n = crate::number::round10(n);
        let frac = n - n.floor();
        Ok(if frac < 0.005 { n.floor() } else { n.ceil() })
    }

    /// Calcula i (em porcentagem por período).
    pub fn solve_i(&self) -> CalcResult<f64> {
        if self.n == 0.0 {
            return Err(CalcError::Financial);
        }
        let signs = [self.pv, self.pmt, self.fv];
        let has_pos = signs.iter().any(|&x| x > 0.0);
        let has_neg = signs.iter().any(|&x| x < 0.0);
        if !(has_pos && has_neg) {
            return Err(CalcError::Financial);
        }
        let f = |r: f64| {
            let (a, b, c) = coefficients(self.n, r, self.begin, self.compound);
            a * self.pv + b * self.pmt + c * self.fv
        };
        // Taxa zero é tratada à parte porque fica na fronteira da varredura.
        if f(0.0) == 0.0 {
            return Ok(0.0);
        }
        solver::find_rate(f).map(|r| r * 100.0).ok_or(CalcError::Financial)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    #[test]
    fn prestacao_de_financiamento() {
        // 360 meses, 0,5% ao mês, 100.000 financiados.
        let t = Tvm { n: 360.0, i: 0.5, pv: 100_000.0, ..Default::default() };
        assert!(close(t.solve_pmt().unwrap(), -599.5505251, 1e-6));
    }

    #[test]
    fn prestacao_antecipada() {
        let t = Tvm { n: 360.0, i: 0.5, pv: 100_000.0, begin: true, ..Default::default() };
        // PMT_begin = PMT_end / (1 + i)
        assert!(close(t.solve_pmt().unwrap(), -599.5505251 / 1.005, 1e-6));
    }

    #[test]
    fn n_arredonda_para_cima() {
        let t = Tvm { i: 8.0, pv: -5000.0, fv: 10_000.0, ..Default::default() };
        assert_eq!(t.solve_n().unwrap(), 10.0);
        let t = Tvm { i: 1.0, pv: 10_000.0, pmt: -300.0, ..Default::default() };
        assert_eq!(t.solve_n().unwrap(), 41.0); // 40,75 → 41
    }

    #[test]
    fn n_inteiro_fica_inteiro() {
        let t = Tvm { i: 0.5, pv: 100_000.0, pmt: -599.5505251, ..Default::default() };
        assert_eq!(t.solve_n().unwrap(), 360.0);
    }

    #[test]
    fn taxa_de_juros() {
        let t = Tvm { n: 360.0, pv: 100_000.0, pmt: -599.5505251, ..Default::default() };
        assert!(close(t.solve_i().unwrap(), 0.5, 1e-8));
        let t = Tvm { n: 10.0, pv: -1000.0, fv: 2000.0, ..Default::default() };
        assert!(close(t.solve_i().unwrap(), (2f64.powf(0.1) - 1.0) * 100.0, 1e-9));
    }

    #[test]
    fn taxa_sem_solucao() {
        let t = Tvm { n: 10.0, pv: 1000.0, fv: 2000.0, ..Default::default() };
        assert_eq!(t.solve_i(), Err(CalcError::Financial));
    }

    #[test]
    fn valor_presente_e_futuro() {
        let t = Tvm { n: 10.0, i: 10.0, pv: -1000.0, ..Default::default() };
        assert!(close(t.solve_fv().unwrap(), 2593.742460, 1e-5));
        let t = Tvm { n: 10.0, i: 10.0, fv: 2593.742460, ..Default::default() };
        assert!(close(t.solve_pv().unwrap(), -1000.0, 1e-5));
    }

    #[test]
    fn taxa_zero() {
        let t = Tvm { n: 10.0, i: 0.0, pv: 1000.0, ..Default::default() };
        assert!(close(t.solve_pmt().unwrap(), -100.0, 1e-12));
        let t = Tvm { n: 10.0, pv: 1000.0, pmt: -100.0, ..Default::default() };
        assert!(close(t.solve_i().unwrap(), 0.0, 1e-9));
    }

    #[test]
    fn periodo_fracionario() {
        // Juros simples no período fracionário (C desligado).
        let t = Tvm { n: 0.5, i: 10.0, pv: -1000.0, ..Default::default() };
        assert!(close(t.solve_fv().unwrap(), 1050.0, 1e-9));
        // Juros compostos (C ligado).
        let t = Tvm { n: 0.5, i: 10.0, pv: -1000.0, compound: true, ..Default::default() };
        assert!(close(t.solve_fv().unwrap(), 1000.0 * 1.1f64.sqrt(), 1e-9));
    }

    #[test]
    fn taxa_invalida() {
        let t = Tvm { n: 10.0, i: -100.0, pv: 1000.0, ..Default::default() };
        assert_eq!(t.solve_pmt(), Err(CalcError::Financial));
    }
}
