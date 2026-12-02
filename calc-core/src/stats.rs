//! Estatística com dois somatórios, como na 12c. Os somatórios ficam nos
//! registradores R1 a R6: n, Σx, Σx², Σy, Σy², Σxy.

use crate::error::{CalcError, CalcResult};

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sums {
    pub n: f64,
    pub sx: f64,
    pub sx2: f64,
    pub sy: f64,
    pub sy2: f64,
    pub sxy: f64,
}

impl Sums {
    pub fn from_regs(r: &[f64]) -> Sums {
        Sums { n: r[1], sx: r[2], sx2: r[3], sy: r[4], sy2: r[5], sxy: r[6] }
    }

    pub fn write_regs(&self, r: &mut [f64]) {
        r[1] = self.n;
        r[2] = self.sx;
        r[3] = self.sx2;
        r[4] = self.sy;
        r[5] = self.sy2;
        r[6] = self.sxy;
    }

    pub fn add(&mut self, x: f64, y: f64, sign: f64) {
        self.n += sign;
        self.sx += sign * x;
        self.sx2 += sign * x * x;
        self.sy += sign * y;
        self.sy2 += sign * y * y;
        self.sxy += sign * x * y;
    }

    /// (x̄, ȳ)
    pub fn mean(&self) -> CalcResult<(f64, f64)> {
        if self.n == 0.0 {
            return Err(CalcError::Statistics);
        }
        Ok((self.sx / self.n, self.sy / self.n))
    }

    /// Desvios-padrão amostrais (sx, sy).
    pub fn std_dev(&self) -> CalcResult<(f64, f64)> {
        let n = self.n;
        if n <= 1.0 {
            return Err(CalcError::Statistics);
        }
        let vx = (n * self.sx2 - self.sx * self.sx) / (n * (n - 1.0));
        let vy = (n * self.sy2 - self.sy * self.sy) / (n * (n - 1.0));
        if vx < -1e-12 || vy < -1e-12 {
            return Err(CalcError::Statistics);
        }
        Ok((vx.max(0.0).sqrt(), vy.max(0.0).sqrt()))
    }

    /// Reta y = a + b·x pelos mínimos quadrados: (a, b).
    pub fn line(&self) -> CalcResult<(f64, f64)> {
        let n = self.n;
        let den = n * self.sx2 - self.sx * self.sx;
        if n <= 1.0 || den == 0.0 {
            return Err(CalcError::Statistics);
        }
        let b = (n * self.sxy - self.sx * self.sy) / den;
        let a = (self.sy - b * self.sx) / n;
        Ok((a, b))
    }

    /// Coeficiente de correlação r.
    pub fn correlation(&self) -> CalcResult<f64> {
        let n = self.n;
        let dx = n * self.sx2 - self.sx * self.sx;
        let dy = n * self.sy2 - self.sy * self.sy;
        let d = (dx * dy).sqrt();
        if n <= 1.0 || !(d > 0.0) {
            return Err(CalcError::Statistics);
        }
        Ok((n * self.sxy - self.sx * self.sy) / d)
    }

    /// Estimativa ŷ para um x, e a correlação r.
    pub fn y_hat(&self, x: f64) -> CalcResult<(f64, f64)> {
        let (a, b) = self.line()?;
        Ok((a + b * x, self.correlation()?))
    }

    /// Estimativa x̂ para um y, e a correlação r.
    pub fn x_hat(&self, y: f64) -> CalcResult<(f64, f64)> {
        let (a, b) = self.line()?;
        if b == 0.0 {
            return Err(CalcError::Statistics);
        }
        Ok(((y - a) / b, self.correlation()?))
    }

    /// Média ponderada: Σxy / Σx (y = valor, x = peso).
    pub fn weighted_mean(&self) -> CalcResult<f64> {
        if self.sx == 0.0 {
            return Err(CalcError::Statistics);
        }
        Ok(self.sxy / self.sx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Sums {
        let mut s = Sums::default();
        for (x, y) in [(2.0, 3.0), (4.0, 5.0), (6.0, 7.0), (8.0, 9.0)] {
            s.add(x, y, 1.0);
        }
        s
    }

    #[test]
    fn medias_e_desvios() {
        let s = sample();
        assert_eq!(s.mean().unwrap(), (5.0, 6.0));
        let (sx, sy) = s.std_dev().unwrap();
        assert!((sx - 2.581988897).abs() < 1e-9);
        assert!((sy - 2.581988897).abs() < 1e-9);
    }

    #[test]
    fn regressao() {
        let s = sample();
        let (y, r) = s.y_hat(10.0).unwrap();
        assert!((y - 11.0).abs() < 1e-12);
        assert!((r - 1.0).abs() < 1e-12);
        let (x, _) = s.x_hat(11.0).unwrap();
        assert!((x - 10.0).abs() < 1e-12);
    }

    #[test]
    fn sem_dados() {
        assert_eq!(Sums::default().mean(), Err(CalcError::Statistics));
    }
}
