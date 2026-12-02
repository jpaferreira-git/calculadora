//! Núcleo de uma calculadora financeira RPN inspirada na HP 12c.
//!
//! Esta biblioteca não tem interface: recebe teclas (`Key`) e expõe o estado
//! do visor (`DisplayState`). A interface gráfica fica em outro crate.
//!
//! ```
//! use calc_core::Calculator;
//!
//! let mut calc = Calculator::new();
//! calc.run("360 n 0.5 i 100000 PV 0 FV PMT").unwrap();
//! assert_eq!(calc.display().text, "-599.55");
//! ```

// Comparações como `!(x > 0.0)` são de propósito: também rejeitam NaN.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod bonds;
pub mod calculator;
pub mod cashflow;
pub mod dates;
pub mod depreciation;
pub mod display;
pub mod error;
pub mod key;
pub mod number;
pub mod solver;
pub mod stats;
pub mod tvm;

pub use calculator::{Calculator, Op};
pub use display::{Annunciators, DisplayMode, DisplayState};
pub use error::CalcError;
pub use key::{Key, KeyLabels, LAYOUT};
