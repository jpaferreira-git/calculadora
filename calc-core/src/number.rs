//! Representação numérica: a 12c guarda números com 10 dígitos significativos
//! e expoente entre -99 e 99. Aqui usamos `f64` e arredondamos cada resultado
//! para 10 dígitos significativos, o que reproduz o comportamento do visor.

/// Maior valor representável (9,999999999 × 10^99).
pub const MAX: f64 = 9.999_999_999e99;
/// Menor valor absoluto não nulo (1 × 10^-99).
pub const MIN: f64 = 1e-99;

/// Arredonda para 10 dígitos significativos.
pub fn round10(x: f64) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    format!("{:.9e}", x).parse().unwrap_or(x)
}

/// Resultado de normalizar um número para a faixa da calculadora.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Normalized {
    pub value: f64,
    /// Verdadeiro quando houve estouro (o visor pisca com 9,999999999 99).
    pub overflow: bool,
}

/// Arredonda para 10 dígitos e limita à faixa ±9,999999999e99.
/// Valores menores que 1e-99 viram zero. Retorna `None` para NaN.
pub fn normalize(x: f64) -> Option<Normalized> {
    if x.is_nan() {
        return None;
    }
    if x.is_infinite() || x.abs() > MAX {
        return Some(Normalized { value: MAX.copysign(x), overflow: true });
    }
    let r = round10(x);
    if r.abs() > MAX {
        return Some(Normalized { value: MAX.copysign(x), overflow: true });
    }
    if r.abs() < MIN {
        return Some(Normalized { value: 0.0, overflow: false });
    }
    Some(Normalized { value: r, overflow: false })
}

/// Arredonda `x` para `d` casas decimais (meio para longe do zero).
pub fn round_decimals(x: f64, d: u32) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    // O `round10` depois de escalar remove o ruído binário (1.005 × 100 vira
    // 100.49999999999999 em binário, mas 100.5 com 10 dígitos).
    let p = 10f64.powi(d as i32);
    let scaled = round10(round10(x.abs()) * p);
    if scaled >= 1e16 {
        return x; // já não há casas decimais para arredondar
    }
    round10(((scaled + 0.5).floor() / p).copysign(x))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arredonda_dez_digitos() {
        assert_eq!(round10(1.0 / 3.0), 0.3333333333);
        assert_eq!(round10(2.0 / 3.0), 0.6666666667);
        assert_eq!(round10(123456789012.0), 123456789000.0);
    }

    #[test]
    fn um_terco_vezes_tres() {
        let x = round10(1.0 / 3.0);
        assert_eq!(round10(x * 3.0), 0.9999999999);
    }

    #[test]
    fn estouro_e_underflow() {
        let n = normalize(1e100).unwrap();
        assert!(n.overflow);
        assert_eq!(n.value, MAX);
        assert_eq!(normalize(1e-100).unwrap().value, 0.0);
        assert!(normalize(f64::NAN).is_none());
    }

    #[test]
    fn arredonda_casas() {
        assert_eq!(round_decimals(1.005, 2), 1.01);
        assert_eq!(round_decimals(-2.345, 2), -2.35);
        assert_eq!(round_decimals(599.55052, 2), 599.55);
    }
}
