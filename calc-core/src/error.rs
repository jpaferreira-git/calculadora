use serde::{Deserialize, Serialize};
use std::fmt;

/// Erros da calculadora, com os mesmos números exibidos pela 12c.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalcError {
    /// Error 0: operação matemática inválida (divisão por zero, raiz de negativo...).
    Math,
    /// Error 1: estouro em aritmética de registradores.
    StorageOverflow,
    /// Error 2: estatística sem dados suficientes.
    Statistics,
    /// Error 3: IRR sem solução encontrada.
    Irr,
    /// Error 5: problema financeiro sem solução (TVM, depreciação, amortização, títulos).
    Financial,
    /// Error 6: registrador ou fluxo de caixa inválido.
    Registers,
    /// Error 7: fluxos de caixa sem mudança de sinal (IRR).
    IrrNoSignChange,
    /// Error 8: data inválida ou fora da faixa.
    Calendar,
}

impl CalcError {
    pub fn code(self) -> u8 {
        match self {
            CalcError::Math => 0,
            CalcError::StorageOverflow => 1,
            CalcError::Statistics => 2,
            CalcError::Irr => 3,
            CalcError::Financial => 5,
            CalcError::Registers => 6,
            CalcError::IrrNoSignChange => 7,
            CalcError::Calendar => 8,
        }
    }
}

impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Error {}", self.code())
    }
}

impl std::error::Error for CalcError {}

pub type CalcResult<T> = Result<T, CalcError>;
