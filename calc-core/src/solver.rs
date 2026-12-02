//! Busca de raízes para taxas de juros (i, IRR, YTM).

/// Procura uma taxa `r` (por período, em fração) com `f(r) = 0` no intervalo
/// (-99,99%, 100000%). Varre o intervalo numa escala logarítmica de (1 + r),
/// escolhe a raiz mais próxima de zero e a refina por bisseção.
pub fn find_rate<F: Fn(f64) -> f64>(f: F) -> Option<f64> {
    const STEPS: usize = 4000;
    let t_min = (1e-4f64).ln(); // r = -99,99%
    let t_max = (1001.0f64).ln(); // r = 100000%
    let rate = |t: f64| t.exp_m1();

    let mut best: Option<(f64, f64)> = None; // (|t| mais próximo de zero, raiz)
    let mut prev_t = t_min;
    let mut prev_f = f(rate(prev_t));
    for k in 1..=STEPS {
        let t = t_min + (t_max - t_min) * k as f64 / STEPS as f64;
        let ft = f(rate(t));
        if prev_f.is_finite() && ft.is_finite() {
            let candidate = if prev_f == 0.0 {
                Some(rate(prev_t))
            } else if prev_f.signum() != ft.signum() {
                Some(bisect(&f, rate(prev_t), rate(t), prev_f))
            } else {
                None
            };
            if let Some(r) = candidate {
                let dist = r.ln_1p().abs();
                if best.is_none_or(|(d, _)| dist < d) {
                    best = Some((dist, r));
                }
            }
        }
        prev_t = t;
        prev_f = ft;
    }
    best.map(|(_, r)| r)
}

/// Bisseção até a precisão da máquina.
pub fn bisect<F: Fn(f64) -> f64>(f: &F, mut a: f64, mut b: f64, mut fa: f64) -> f64 {
    for _ in 0..200 {
        let m = 0.5 * (a + b);
        if m == a || m == b {
            break;
        }
        let fm = f(m);
        if fm == 0.0 {
            return m;
        }
        if fm.signum() == fa.signum() {
            a = m;
            fa = fm;
        } else {
            b = m;
        }
    }
    0.5 * (a + b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acha_taxa_simples() {
        let r = find_rate(|r| 100.0 * (1.0 + r) - 110.0).unwrap();
        assert!((r - 0.10).abs() < 1e-12);
    }

    #[test]
    fn prefere_raiz_perto_de_zero() {
        // Raízes em 5% e 300%.
        let r = find_rate(|r| (r - 0.05) * (r - 3.0)).unwrap();
        assert!((r - 0.05).abs() < 1e-12);
    }

    #[test]
    fn sem_raiz() {
        assert!(find_rate(|r| 1.0 + r * r).is_none());
    }
}
