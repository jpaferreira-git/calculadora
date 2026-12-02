//! Fluxos de caixa: NPV e IRR.
//!
//! Cada fluxo é um par (valor, quantidade de repetições Nj). O primeiro par é
//! o CFo, no instante 0.

use crate::error::{CalcError, CalcResult};
use crate::solver;

fn npv_at(flows: &[(f64, u32)], r: f64) -> f64 {
    let l = r.ln_1p();
    let mut t = 0.0;
    let mut sum = 0.0;
    for &(cf, count) in flows {
        for _ in 0..count.max(1) {
            sum += cf * (-t * l).exp();
            t += 1.0;
        }
    }
    sum
}

/// Valor presente líquido com taxa `i` em porcentagem por período.
pub fn npv(flows: &[(f64, u32)], i: f64) -> CalcResult<f64> {
    let r = i / 100.0;
    if r <= -1.0 {
        return Err(CalcError::Financial);
    }
    let v = npv_at(flows, r);
    if v.is_finite() { Ok(v) } else { Err(CalcError::Financial) }
}

/// Taxa interna de retorno, em porcentagem por período.
pub fn irr(flows: &[(f64, u32)]) -> CalcResult<f64> {
    let has_pos = flows.iter().any(|&(cf, _)| cf > 0.0);
    let has_neg = flows.iter().any(|&(cf, _)| cf < 0.0);
    if !(has_pos && has_neg) {
        return Err(CalcError::IrrNoSignChange);
    }
    if npv_at(flows, 0.0) == 0.0 {
        return Ok(0.0);
    }
    solver::find_rate(|r| npv_at(flows, r))
        .map(|r| r * 100.0)
        .ok_or(CalcError::Irr)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn npv_exemplo_imovel() {
        // Investimento de 80.000 com retornos ao longo de 5 anos, a 13% a.a.
        // Valor de referência calculado à parte: Σ CFt / 1,13^t.
        let flows = [(-80_000.0, 1), (500.0, 1), (4_500.0, 1), (5_500.0, 1), (4_500.0, 1), (130_000.0, 1)];
        let v = npv(&flows, 13.0).unwrap();
        assert!((v - 1097.1397983).abs() < 1e-6, "{v}");
        // Fluxos repetidos (Nj) dão o mesmo resultado que fluxos separados.
        let grouped = [(-100.0, 1), (30.0, 3), (50.0, 1)];
        let expanded = [(-100.0, 1), (30.0, 1), (30.0, 1), (30.0, 1), (50.0, 1)];
        assert!((npv(&grouped, 7.0).unwrap() - npv(&expanded, 7.0).unwrap()).abs() < 1e-12);
    }

    #[test]
    fn irr_com_repeticoes() {
        let flows = [(-1000.0, 1), (300.0, 4)];
        let r = irr(&flows).unwrap();
        assert!(npv(&flows, r).unwrap().abs() < 1e-8);
        assert!((r - 7.713847).abs() < 1e-5, "{r}");
    }

    #[test]
    fn irr_sem_mudanca_de_sinal() {
        assert_eq!(irr(&[(100.0, 1), (100.0, 3)]), Err(CalcError::IrrNoSignChange));
    }
}
