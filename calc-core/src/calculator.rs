//! A máquina de estados da calculadora: recebe teclas, mantém a pilha RPN,
//! os registradores e o que aparece no visor.

use serde::{Deserialize, Serialize};

use crate::bonds;
use crate::cashflow;
use crate::dates::{self, Date};
use crate::depreciation::{self, Method};
use crate::display::{self, Annunciators, DisplayMode, DisplayState};
use crate::error::{CalcError, CalcResult};
use crate::key::Key;
use crate::number;
use crate::stats::Sums;
use crate::tvm::Tvm;

/// Registradores financeiros.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FinReg {
    N,
    I,
    Pv,
    Pmt,
    Fv,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Arith {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoTarget {
    /// Registrador R0..R9 (0 a 9) ou R.0..R.9 (10 a 19), com aritmética opcional.
    Reg { index: usize, arith: Option<Arith> },
    Fin(FinReg),
    /// STO EEX: liga/desliga juros compostos no período fracionário (C).
    ToggleCompound,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RclTarget {
    Reg(usize),
    Fin(FinReg),
    Cf0,
    Cfj,
    Nj,
}

/// Todas as operações da calculadora, já resolvidas a partir das teclas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    // Entrada de números
    Digit(u8),
    Dot,
    Eex,
    Chs,
    Enter,
    // Aritmética e pilha
    Add,
    Sub,
    Mul,
    Div,
    Yx,
    Recip,
    PctT,
    DeltaPct,
    Pct,
    RollDown,
    Swap,
    Clx,
    LastX,
    Sqrt,
    Exp,
    Ln,
    Frac,
    Intg,
    Factorial,
    Square,
    // Financeiras
    Fin(FinReg),
    Times12,
    Div12,
    Amort,
    Int,
    Npv,
    Irr,
    Cf0,
    Cfj,
    Nj,
    Price,
    Ytm,
    Sl,
    Soyd,
    Db,
    Begin,
    End,
    // Datas
    Date,
    DeltaDays,
    Dmy,
    Mdy,
    // Estatística
    SigmaPlus,
    SigmaMinus,
    Mean,
    StdDev,
    YHat,
    XHat,
    WeightedMean,
    // Limpeza e visor
    ClearSigma,
    ClearFin,
    ClearReg,
    ClearPrefix,
    Rnd,
    Fix(u8),
    Sci,
    // Memória
    Sto(StoTarget),
    Rcl(RclTarget),
    /// Teclas de programação, que não fazem nada nesta calculadora.
    Nop,
}

impl Op {
    /// Função principal (branca) de uma tecla.
    pub fn primary(key: Key) -> Option<Op> {
        use Key::*;
        if let Some(d) = key.digit() {
            return Some(Op::Digit(d));
        }
        Some(match key {
            N => Op::Fin(FinReg::N),
            I => Op::Fin(FinReg::I),
            Pv => Op::Fin(FinReg::Pv),
            Pmt => Op::Fin(FinReg::Pmt),
            Fv => Op::Fin(FinReg::Fv),
            Chs => Op::Chs,
            Div => Op::Div,
            Yx => Op::Yx,
            Recip => Op::Recip,
            PctT => Op::PctT,
            DeltaPct => Op::DeltaPct,
            Pct => Op::Pct,
            Eex => Op::Eex,
            Mul => Op::Mul,
            Rs | Sst => Op::Nop,
            RollDown => Op::RollDown,
            Swap => Op::Swap,
            Clx => Op::Clx,
            Enter => Op::Enter,
            Sub => Op::Sub,
            Dot => Op::Dot,
            SigmaPlus => Op::SigmaPlus,
            Add => Op::Add,
            _ => return None,
        })
    }

    /// Função dourada (depois de f).
    pub fn gold(key: Key) -> Option<Op> {
        use Key::*;
        if let Some(d) = key.digit() {
            return Some(Op::Fix(d));
        }
        Some(match key {
            N => Op::Amort,
            I => Op::Int,
            Pv => Op::Npv,
            Pmt => Op::Rnd,
            Fv => Op::Irr,
            Yx => Op::Price,
            Recip => Op::Ytm,
            PctT => Op::Sl,
            DeltaPct => Op::Soyd,
            Pct => Op::Db,
            Rs | RollDown => Op::Nop,
            Sst => Op::ClearSigma,
            Swap => Op::ClearFin,
            Clx => Op::ClearReg,
            Enter => Op::ClearPrefix,
            Dot => Op::Sci,
            _ => return None,
        })
    }

    /// Função azul (depois de g).
    pub fn blue(key: Key) -> Option<Op> {
        use Key::*;
        Some(match key {
            N => Op::Times12,
            I => Op::Div12,
            Pv => Op::Cf0,
            Pmt => Op::Cfj,
            Fv => Op::Nj,
            Chs => Op::Date,
            D7 => Op::Begin,
            D8 => Op::End,
            D9 => Op::Nop, // MEM (memória de programa)
            Yx => Op::Sqrt,
            Recip => Op::Exp,
            PctT => Op::Ln,
            DeltaPct => Op::Frac,
            Pct => Op::Intg,
            Eex => Op::DeltaDays,
            D4 => Op::Dmy,
            D5 => Op::Mdy,
            D6 => Op::WeightedMean,
            Mul => Op::Square,
            Rs | Sst | RollDown | Swap | Clx => Op::Nop,
            D1 => Op::XHat,
            D2 => Op::YHat,
            D3 => Op::Factorial,
            D0 => Op::Mean,
            Dot => Op::StdDev,
            SigmaPlus => Op::SigmaMinus,
            Add => Op::LastX,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Pending {
    #[default]
    None,
    F,
    G,
    Sto { arith: Option<Arith>, dot: bool },
    Rcl { dot: bool, g: bool },
}

/// Número sendo digitado.
#[derive(Debug, Clone, Default, PartialEq)]
struct Entry {
    mantissa: String,
    negative: bool,
    exponent: Option<String>,
    exp_negative: bool,
}

impl Entry {
    fn digit_count(&self) -> usize {
        self.mantissa.chars().filter(|c| c.is_ascii_digit()).count()
    }

    fn value(&self) -> f64 {
        let mut m = self.mantissa.clone();
        if !m.chars().any(|c| c.is_ascii_digit()) {
            m = "0".into();
        }
        if m.ends_with('.') {
            m.push('0');
        }
        let e: i32 = self.exponent.as_deref().filter(|s| !s.is_empty()).map_or(0, |s| s.parse().unwrap());
        let e = if self.exp_negative { -e } else { e };
        let v: f64 = format!("{m}e{e}").parse().unwrap_or(0.0);
        if self.negative { -v } else { v }
    }

    fn display(&self, comma_decimal: bool) -> String {
        let (dec, thousands) = if comma_decimal { (',', '.') } else { ('.', ',') };
        let (int_part, frac_part) = match self.mantissa.split_once('.') {
            Some((a, b)) => (a.to_string(), b.to_string()),
            None => (self.mantissa.clone(), String::new()),
        };
        let int_part = if int_part.is_empty() { "0".to_string() } else { int_part };
        let mut grouped = String::new();
        let len = int_part.len();
        for (k, c) in int_part.chars().enumerate() {
            if k > 0 && (len - k) % 3 == 0 {
                grouped.push(thousands);
            }
            grouped.push(c);
        }
        let sign = if self.negative { "-" } else { "" };
        let mut text = format!("{sign}{grouped}{dec}{frac_part}");
        if let Some(exp) = &self.exponent {
            let es = if self.exp_negative { '-' } else { ' ' };
            text = format!("{text} {es}{exp:0>2}");
        }
        text
    }
}

#[derive(Debug, Clone)]
struct Transient {
    pending: Pending,
    entry: Option<Entry>,
    lift: bool,
    error: Option<CalcError>,
    fin_chain: bool,
    message: Option<String>,
    overflow: bool,
}

impl Default for Transient {
    fn default() -> Self {
        Transient {
            pending: Pending::None,
            entry: None,
            lift: true,
            error: None,
            fin_chain: false,
            message: None,
            overflow: false,
        }
    }
}

/// Estado completo da calculadora. Tudo o que não é transitório é salvo
/// (memória contínua). Campos ausentes num estado salvo antigo recebem o
/// valor padrão.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Calculator {
    /// Pilha: X, Y, Z, T.
    pub stack: [f64; 4],
    pub last_x: f64,
    /// R0..R9 e R.0..R.9. Também guardam os fluxos de caixa (CFo = R0,
    /// CFj = Rj) e os somatórios estatísticos (R1..R6).
    pub regs: [f64; 20],
    /// Repetições Nj de cada fluxo de caixa.
    pub nj: [u32; 20],
    pub n: f64,
    pub i: f64,
    pub pv: f64,
    pub pmt: f64,
    pub fv: f64,
    pub begin: bool,
    pub dmy: bool,
    pub compound: bool,
    pub mode: DisplayMode,
    pub comma_decimal: bool,
    #[serde(skip)]
    t: Transient,
}

impl Default for Calculator {
    fn default() -> Self {
        Calculator {
            stack: [0.0; 4],
            last_x: 0.0,
            regs: [0.0; 20],
            nj: [1; 20],
            n: 0.0,
            i: 0.0,
            pv: 0.0,
            pmt: 0.0,
            fv: 0.0,
            begin: false,
            dmy: false,
            compound: false,
            mode: DisplayMode::default(),
            comma_decimal: false,
            t: Transient::default(),
        }
    }
}

impl Calculator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn x(&self) -> f64 {
        self.stack[0]
    }

    pub fn y(&self) -> f64 {
        self.stack[1]
    }

    pub fn z(&self) -> f64 {
        self.stack[2]
    }

    pub fn t(&self) -> f64 {
        self.stack[3]
    }

    pub fn error(&self) -> Option<CalcError> {
        self.t.error
    }

    /// Troca ponto por vírgula decimal (na 12c: ON + .).
    pub fn toggle_decimal_separator(&mut self) {
        self.comma_decimal = !self.comma_decimal;
    }

    /// Coloca um número no visor como se tivesse sido digitado (usado para
    /// colar da área de transferência).
    pub fn input_value(&mut self, v: f64) {
        self.t.error = None;
        self.t.message = None;
        self.t.pending = Pending::None;
        self.t.entry = None;
        self.t.fin_chain = false;
        self.t.overflow = false;
        if let Err(e) = self.push(v) {
            self.t.error = Some(e);
        }
    }

    /// O valor de X como texto simples, com até 10 dígitos significativos e o
    /// separador decimal atual (usado para copiar).
    pub fn x_text(&self) -> String {
        let x = number::round10(self.x());
        let text = if x != 0.0 && (x.abs() >= 1e10 || x.abs() < 1e-9) {
            format!("{x:e}")
        } else {
            format!("{x}")
        };
        if self.comma_decimal { text.replace('.', ",") } else { text }
    }

    /// Digita uma sequência de teclas, como `"10000 PV 1 i 300 CHS PMT"`.
    pub fn run(&mut self, seq: &str) -> Result<(), String> {
        for key in Key::parse_sequence(seq)? {
            self.press(key);
        }
        Ok(())
    }

    /// Processa uma tecla física.
    pub fn press(&mut self, key: Key) {
        self.t.message = None;
        if self.t.error.is_some() {
            // Qualquer tecla apenas apaga a mensagem de erro.
            self.t.error = None;
            self.t.pending = Pending::None;
            return;
        }
        if key == Key::On {
            self.t.pending = Pending::None;
            return;
        }
        let pending = std::mem::take(&mut self.t.pending);
        let op = match pending {
            Pending::None => match key {
                Key::F => return self.t.pending = Pending::F,
                Key::G => return self.t.pending = Pending::G,
                Key::Sto => return self.t.pending = Pending::Sto { arith: None, dot: false },
                Key::Rcl => return self.t.pending = Pending::Rcl { dot: false, g: false },
                _ => Op::primary(key),
            },
            Pending::F | Pending::G => match key {
                Key::F => return self.t.pending = Pending::F,
                Key::G => return self.t.pending = Pending::G,
                _ if pending == Pending::F => Op::gold(key),
                _ => Op::blue(key),
            },
            Pending::Sto { arith, dot } => self.sto_key(key, arith, dot),
            Pending::Rcl { dot, g } => self.rcl_key(key, dot, g),
        };
        if let Some(op) = op {
            self.execute(op);
        }
    }

    fn sto_key(&mut self, key: Key, arith: Option<Arith>, dot: bool) -> Option<Op> {
        let a = match key {
            Key::Add => Some(Arith::Add),
            Key::Sub => Some(Arith::Sub),
            Key::Mul => Some(Arith::Mul),
            Key::Div => Some(Arith::Div),
            _ => None,
        };
        if let (Some(a), None, false) = (a, arith, dot) {
            self.t.pending = Pending::Sto { arith: Some(a), dot };
            return None;
        }
        if key == Key::Dot && !dot {
            self.t.pending = Pending::Sto { arith, dot: true };
            return None;
        }
        if let Some(d) = key.digit() {
            let index = d as usize + if dot { 10 } else { 0 };
            return Some(Op::Sto(StoTarget::Reg { index, arith }));
        }
        if arith.is_some() || dot {
            return None;
        }
        let fin = match key {
            Key::N => FinReg::N,
            Key::I => FinReg::I,
            Key::Pv => FinReg::Pv,
            Key::Pmt => FinReg::Pmt,
            Key::Fv => FinReg::Fv,
            Key::Eex => return Some(Op::Sto(StoTarget::ToggleCompound)),
            Key::F => {
                self.t.pending = Pending::F;
                return None;
            }
            Key::G => {
                self.t.pending = Pending::G;
                return None;
            }
            _ => return None,
        };
        Some(Op::Sto(StoTarget::Fin(fin)))
    }

    fn rcl_key(&mut self, key: Key, dot: bool, g: bool) -> Option<Op> {
        if g {
            if key == Key::G {
                self.t.pending = Pending::Rcl { dot, g: true };
                return None;
            }
            return match key {
                Key::Pv => Some(Op::Rcl(RclTarget::Cf0)),
                Key::Pmt => Some(Op::Rcl(RclTarget::Cfj)),
                Key::Fv => Some(Op::Rcl(RclTarget::Nj)),
                _ => None,
            };
        }
        if let Some(d) = key.digit() {
            return Some(Op::Rcl(RclTarget::Reg(d as usize + if dot { 10 } else { 0 })));
        }
        if dot {
            return None;
        }
        let fin = match key {
            Key::Dot => {
                self.t.pending = Pending::Rcl { dot: true, g };
                return None;
            }
            Key::G => {
                self.t.pending = Pending::Rcl { dot, g: true };
                return None;
            }
            Key::N => FinReg::N,
            Key::I => FinReg::I,
            Key::Pv => FinReg::Pv,
            Key::Pmt => FinReg::Pmt,
            Key::Fv => FinReg::Fv,
            _ => return None,
        };
        Some(Op::Rcl(RclTarget::Fin(fin)))
    }

    /// Executa uma operação. Em caso de erro o estado não muda e o visor
    /// mostra "Error n" até a próxima tecla.
    pub fn execute(&mut self, op: Op) {
        if let Err(e) = self.apply(op) {
            self.t.error = Some(e);
        }
    }

    /// O que o visor mostra agora.
    pub fn display(&self) -> DisplayState {
        let annunciators = Annunciators {
            f: self.t.pending == Pending::F,
            g: self.t.pending == Pending::G || matches!(self.t.pending, Pending::Rcl { g: true, .. }),
            begin: self.begin,
            dmy: self.dmy,
            compound: self.compound,
        };
        let (text, error) = if let Some(e) = self.t.error {
            (e.to_string(), true)
        } else if let Some(m) = &self.t.message {
            (m.clone(), false)
        } else if let Some(entry) = &self.t.entry {
            (entry.display(self.comma_decimal), false)
        } else {
            (display::format_number(self.x(), self.mode, self.comma_decimal), false)
        };
        DisplayState { text, annunciators, blinking: self.t.overflow, error }
    }

    // ---- Auxiliares da pilha ----

    fn norm(&mut self, v: f64) -> CalcResult<f64> {
        let n = number::normalize(v).ok_or(CalcError::Math)?;
        if n.overflow {
            self.t.overflow = true;
        }
        Ok(n.value)
    }

    fn lift_stack(&mut self) {
        self.stack[3] = self.stack[2];
        self.stack[2] = self.stack[1];
        self.stack[1] = self.stack[0];
    }

    fn push(&mut self, v: f64) -> CalcResult<()> {
        let v = self.norm(v)?;
        if self.t.lift {
            self.lift_stack();
        }
        self.stack[0] = v;
        self.t.lift = true;
        Ok(())
    }

    fn unary(&mut self, f: impl FnOnce(f64) -> CalcResult<f64>) -> CalcResult<()> {
        let x = self.x();
        let r = f(x)?;
        let r = self.norm(r)?;
        self.last_x = x;
        self.stack[0] = r;
        self.t.lift = true;
        Ok(())
    }

    fn binary(&mut self, f: impl FnOnce(f64, f64) -> CalcResult<f64>) -> CalcResult<()> {
        let (x, y) = (self.x(), self.y());
        let r = f(y, x)?;
        let r = self.norm(r)?;
        self.last_x = x;
        self.stack[1] = self.stack[2];
        self.stack[2] = self.stack[3];
        self.stack[0] = r;
        self.t.lift = true;
        Ok(())
    }

    /// Como `binary`, mas mantém Y (usado por %, Δ% e %T).
    fn keep_y(&mut self, f: impl FnOnce(f64, f64) -> CalcResult<f64>) -> CalcResult<()> {
        let (x, y) = (self.x(), self.y());
        let r = f(y, x)?;
        let r = self.norm(r)?;
        self.last_x = x;
        self.stack[0] = r;
        self.t.lift = true;
        Ok(())
    }

    fn start_entry(&mut self) {
        if self.t.lift {
            self.lift_stack();
        }
        self.t.entry = Some(Entry::default());
        self.t.lift = true;
    }

    fn update_entry_x(&mut self) {
        if let Some(e) = &self.t.entry {
            let v = e.value();
            let v = number::normalize(v).map_or(0.0, |n| n.value);
            self.stack[0] = v;
        }
    }

    fn tvm(&self) -> Tvm {
        Tvm { n: self.n, i: self.i, pv: self.pv, pmt: self.pmt, fv: self.fv, begin: self.begin, compound: self.compound }
    }

    fn fin_value(&self, r: FinReg) -> f64 {
        match r {
            FinReg::N => self.n,
            FinReg::I => self.i,
            FinReg::Pv => self.pv,
            FinReg::Pmt => self.pmt,
            FinReg::Fv => self.fv,
        }
    }

    fn set_fin(&mut self, r: FinReg, v: f64) {
        match r {
            FinReg::N => self.n = v,
            FinReg::I => self.i = v,
            FinReg::Pv => self.pv = v,
            FinReg::Pmt => self.pmt = v,
            FinReg::Fv => self.fv = v,
        }
    }

    fn display_decimals(&self) -> u32 {
        match self.mode {
            DisplayMode::Fix(d) => d as u32,
            DisplayMode::Sci => 9,
        }
    }

    fn flows(&self) -> CalcResult<Vec<(f64, u32)>> {
        let n = self.n;
        if n < 0.0 || n.fract() != 0.0 || n > 19.0 {
            return Err(CalcError::Registers);
        }
        Ok((0..=n as usize).map(|k| (self.regs[k], self.nj[k])).collect())
    }

    fn date_from(&self, v: f64) -> CalcResult<Date> {
        Date::from_number(v, self.dmy)
    }

    // ---- Execução ----

    fn apply(&mut self, op: Op) -> CalcResult<()> {
        self.t.overflow = false;
        let entering = matches!(op, Op::Digit(_) | Op::Dot | Op::Eex)
            || (op == Op::Chs && self.t.entry.is_some());
        if !entering {
            self.t.entry = None;
        }
        let chain = self.t.fin_chain;
        self.t.fin_chain = false;

        match op {
            Op::Digit(d) => {
                if self.t.entry.is_none() {
                    self.start_entry();
                }
                let e = self.t.entry.as_mut().unwrap();
                if let Some(exp) = &mut e.exponent {
                    exp.push(char::from(b'0' + d));
                    if exp.len() > 2 {
                        exp.remove(0);
                    }
                } else if e.digit_count() < 10 {
                    e.mantissa.push(char::from(b'0' + d));
                }
                self.update_entry_x();
            }
            Op::Dot => {
                if self.t.entry.is_none() {
                    self.start_entry();
                }
                let e = self.t.entry.as_mut().unwrap();
                if e.exponent.is_none() && !e.mantissa.contains('.') {
                    if e.mantissa.is_empty() {
                        e.mantissa.push('0');
                    }
                    e.mantissa.push('.');
                }
            }
            Op::Eex => {
                if self.t.entry.is_none() {
                    self.start_entry();
                }
                let e = self.t.entry.as_mut().unwrap();
                if e.exponent.is_none() && e.digit_count() <= 7 {
                    if e.digit_count() == 0 {
                        e.mantissa = "1".into();
                    }
                    e.exponent = Some(String::new());
                }
                self.update_entry_x();
            }
            Op::Chs => {
                if let Some(e) = &mut self.t.entry {
                    if e.exponent.is_some() {
                        e.exp_negative = !e.exp_negative;
                    } else {
                        e.negative = !e.negative;
                    }
                    self.update_entry_x();
                } else {
                    self.stack[0] = -self.stack[0];
                }
            }
            Op::Enter => {
                self.lift_stack();
                self.t.lift = false;
            }
            Op::Add => self.binary(|y, x| Ok(y + x))?,
            Op::Sub => self.binary(|y, x| Ok(y - x))?,
            Op::Mul => self.binary(|y, x| Ok(y * x))?,
            Op::Div => self.binary(|y, x| if x == 0.0 { Err(CalcError::Math) } else { Ok(y / x) })?,
            Op::Yx => self.binary(|y, x| {
                if (y == 0.0 && x <= 0.0) || (y < 0.0 && x.fract() != 0.0) {
                    Err(CalcError::Math)
                } else {
                    Ok(y.powf(x))
                }
            })?,
            Op::Recip => self.unary(|x| if x == 0.0 { Err(CalcError::Math) } else { Ok(1.0 / x) })?,
            Op::PctT => self.keep_y(|y, x| if y == 0.0 { Err(CalcError::Math) } else { Ok(100.0 * x / y) })?,
            Op::DeltaPct => self.keep_y(|y, x| if y == 0.0 { Err(CalcError::Math) } else { Ok(100.0 * (x - y) / y) })?,
            Op::Pct => self.keep_y(|y, x| Ok(y * x / 100.0))?,
            Op::RollDown => {
                self.stack.rotate_left(1);
                self.t.lift = true;
            }
            Op::Swap => {
                self.stack.swap(0, 1);
                self.t.lift = true;
            }
            Op::Clx => {
                self.stack[0] = 0.0;
                self.t.lift = false;
            }
            Op::LastX => self.push(self.last_x)?,
            Op::Sqrt => self.unary(|x| if x < 0.0 { Err(CalcError::Math) } else { Ok(x.sqrt()) })?,
            Op::Exp => self.unary(|x| Ok(x.exp()))?,
            Op::Ln => self.unary(|x| if x <= 0.0 { Err(CalcError::Math) } else { Ok(x.ln()) })?,
            Op::Frac => self.unary(|x| Ok(x.fract()))?,
            Op::Intg => self.unary(|x| Ok(x.trunc()))?,
            Op::Square => self.unary(|x| Ok(x * x))?,
            Op::Factorial => self.unary(|x| {
                if x < 0.0 || x.fract() != 0.0 {
                    return Err(CalcError::Math);
                }
                Ok((1..=(x.min(200.0) as u32)).fold(1.0, |acc, k| acc * k as f64))
            })?,

            // ---- Financeiras ----
            Op::Fin(reg) => {
                if chain {
                    let t = self.tvm();
                    let v = match reg {
                        FinReg::N => t.solve_n()?,
                        FinReg::I => t.solve_i()?,
                        FinReg::Pv => t.solve_pv()?,
                        FinReg::Pmt => t.solve_pmt()?,
                        FinReg::Fv => t.solve_fv()?,
                    };
                    let v = self.norm(v)?;
                    self.set_fin(reg, v);
                    self.push(v)?;
                } else {
                    self.set_fin(reg, self.x());
                    self.t.lift = true;
                }
                self.t.fin_chain = true;
            }
            Op::Times12 => {
                self.unary(|x| Ok(x * 12.0))?;
                self.n = self.x();
                self.t.fin_chain = true;
            }
            Op::Div12 => {
                self.unary(|x| Ok(x / 12.0))?;
                self.i = self.x();
                self.t.fin_chain = true;
            }
            Op::Amort => self.amortize()?,
            Op::Int => {
                let base = -self.pv * self.i / 100.0 * self.n;
                let (i360, i365, principal) = (self.norm(base / 360.0)?, self.norm(base / 365.0)?, -self.pv);
                self.push(i365)?;
                self.push(principal)?;
                self.push(i360)?;
            }
            Op::Npv => {
                let v = cashflow::npv(&self.flows()?, self.i)?;
                let v = self.norm(v)?;
                self.pv = v;
                self.push(v)?;
            }
            Op::Irr => {
                let v = cashflow::irr(&self.flows()?)?;
                let v = self.norm(v)?;
                self.i = v;
                self.push(v)?;
            }
            Op::Cf0 => {
                self.regs[0] = self.x();
                self.nj[0] = 1;
                self.n = 0.0;
                self.t.lift = true;
            }
            Op::Cfj => {
                if self.n < 0.0 || self.n.fract() != 0.0 || self.n >= 19.0 {
                    return Err(CalcError::Registers);
                }
                let k = self.n as usize + 1;
                self.regs[k] = self.x();
                self.nj[k] = 1;
                self.n = k as f64;
                self.t.lift = true;
            }
            Op::Nj => {
                let count = self.x();
                if !(1.0..=99.0).contains(&count) || count.fract() != 0.0 {
                    return Err(CalcError::Registers);
                }
                let k = self.flows()?.len() - 1;
                self.nj[k] = count as u32;
                self.t.lift = true;
            }
            Op::Price => {
                let settlement = self.date_from(self.y())?;
                let maturity = self.date_from(self.x())?;
                let (p, ai) = bonds::price(self.i, self.pmt, settlement, maturity)?;
                let (p, ai) = (self.norm(p)?, self.norm(ai)?);
                self.last_x = self.x();
                self.stack[0] = p;
                self.stack[1] = ai;
                self.t.lift = true;
            }
            Op::Ytm => {
                let settlement = self.date_from(self.y())?;
                let maturity = self.date_from(self.x())?;
                let y = bonds::yield_to_maturity(self.pv, self.pmt, settlement, maturity)?;
                self.binary(|_, _| Ok(y))?;
            }
            Op::Sl | Op::Soyd | Op::Db => {
                let method = match op {
                    Op::Sl => Method::StraightLine,
                    Op::Soyd => Method::SumOfYearsDigits,
                    _ => Method::DecliningBalance,
                };
                let (dep, rem) = depreciation::depreciate(method, self.pv, self.fv, self.n, self.i, self.x())?;
                let (dep, rem) = (self.norm(dep)?, self.norm(rem)?);
                self.last_x = self.x();
                self.stack[0] = rem;
                self.t.lift = true;
                self.push(dep)?;
            }
            Op::Begin => self.begin = true,
            Op::End => self.begin = false,

            // ---- Datas ----
            Op::Date => {
                let start = self.date_from(self.y())?;
                let days = self.x();
                if days.fract() != 0.0 {
                    return Err(CalcError::Calendar);
                }
                let d = start.add_days(days as i64)?;
                let dmy = self.dmy;
                self.binary(|_, _| Ok(d.to_number(dmy)))?;
                self.t.message = Some(d.display_text(self.dmy, self.comma_decimal));
            }
            Op::DeltaDays => {
                let d1 = self.date_from(self.y())?;
                let d2 = self.date_from(self.x())?;
                self.last_x = self.x();
                self.stack[0] = dates::actual_days(d1, d2) as f64;
                self.stack[1] = dates::days_30_360(d1, d2) as f64;
                self.t.lift = true;
            }
            Op::Dmy => self.dmy = true,
            Op::Mdy => self.dmy = false,

            // ---- Estatística ----
            Op::SigmaPlus | Op::SigmaMinus => {
                let (x, y) = (self.x(), self.y());
                let mut s = Sums::from_regs(&self.regs);
                s.add(x, y, if op == Op::SigmaPlus { 1.0 } else { -1.0 });
                s.write_regs(&mut self.regs);
                self.last_x = x;
                self.stack[0] = s.n;
                self.t.lift = false;
            }
            Op::Mean => {
                let (mx, my) = Sums::from_regs(&self.regs).mean()?;
                self.push(my)?;
                self.push(mx)?;
            }
            Op::StdDev => {
                let (sx, sy) = Sums::from_regs(&self.regs).std_dev()?;
                self.push(sy)?;
                self.push(sx)?;
            }
            Op::YHat | Op::XHat => {
                let s = Sums::from_regs(&self.regs);
                let x = self.x();
                let (est, r) = if op == Op::YHat { s.y_hat(x)? } else { s.x_hat(x)? };
                let (est, r) = (self.norm(est)?, self.norm(r)?);
                self.last_x = x;
                self.stack[0] = r;
                self.t.lift = true;
                self.push(est)?;
            }
            Op::WeightedMean => {
                let w = Sums::from_regs(&self.regs).weighted_mean()?;
                self.push(w)?;
            }

            // ---- Limpeza e visor ----
            Op::ClearSigma => {
                self.regs[1..=6].fill(0.0);
                self.stack = [0.0; 4];
            }
            Op::ClearFin => {
                self.n = 0.0;
                self.i = 0.0;
                self.pv = 0.0;
                self.pmt = 0.0;
                self.fv = 0.0;
            }
            Op::ClearReg => {
                self.stack = [0.0; 4];
                self.last_x = 0.0;
                self.regs = [0.0; 20];
                self.nj = [1; 20];
                self.n = 0.0;
                self.i = 0.0;
                self.pv = 0.0;
                self.pmt = 0.0;
                self.fv = 0.0;
            }
            Op::ClearPrefix => {
                self.t.message = Some(display::mantissa(self.x()));
            }
            Op::Rnd => {
                let d = self.display_decimals();
                let sci = self.mode == DisplayMode::Sci;
                self.unary(|x| {
                    Ok(if sci {
                        format!("{:.6e}", x).parse().unwrap_or(x)
                    } else {
                        number::round_decimals(x, d)
                    })
                })?;
            }
            Op::Fix(d) => self.mode = DisplayMode::Fix(d),
            Op::Sci => self.mode = DisplayMode::Sci,

            // ---- Memória ----
            Op::Sto(target) => match target {
                StoTarget::Reg { index, arith } => {
                    if index >= 20 {
                        return Err(CalcError::Registers);
                    }
                    let x = self.x();
                    let old = self.regs[index];
                    let v = match arith {
                        None => x,
                        Some(Arith::Add) => old + x,
                        Some(Arith::Sub) => old - x,
                        Some(Arith::Mul) => old * x,
                        Some(Arith::Div) => {
                            if x == 0.0 {
                                return Err(CalcError::Math);
                            }
                            old / x
                        }
                    };
                    let n = number::normalize(v).ok_or(CalcError::Math)?;
                    if n.overflow {
                        return Err(CalcError::StorageOverflow);
                    }
                    self.regs[index] = n.value;
                    self.t.lift = true;
                }
                StoTarget::Fin(reg) => {
                    self.set_fin(reg, self.x());
                    self.t.lift = true;
                }
                StoTarget::ToggleCompound => self.compound = !self.compound,
            },
            Op::Rcl(target) => {
                let v = match target {
                    RclTarget::Reg(index) => *self.regs.get(index).ok_or(CalcError::Registers)?,
                    RclTarget::Fin(reg) => self.fin_value(reg),
                    RclTarget::Cf0 => self.regs[0],
                    RclTarget::Cfj => {
                        let k = self.flows()?.len() - 1;
                        let v = self.regs[k];
                        if k > 0 {
                            self.n = (k - 1) as f64;
                        }
                        v
                    }
                    RclTarget::Nj => {
                        let k = self.flows()?.len() - 1;
                        self.nj[k] as f64
                    }
                };
                self.push(v)?;
            }
            Op::Nop => {}
        }
        Ok(())
    }

    /// f AMORT: amortiza X prestações. Os juros de cada período são
    /// arredondados para as casas decimais do visor, como na 12c.
    fn amortize(&mut self) -> CalcResult<()> {
        let count = self.x();
        if count <= 0.0 || count.fract() != 0.0 {
            return Err(CalcError::Financial);
        }
        let r = self.i / 100.0;
        let d = self.display_decimals();
        let mut balance = self.pv;
        let mut total_int = 0.0;
        let mut total_prin = 0.0;
        for k in 0..count as u64 {
            let first = self.n == 0.0 && k == 0;
            let interest = if self.begin && first { 0.0 } else { number::round_decimals(-balance * r, d) };
            let principal = self.pmt - interest;
            balance += principal;
            total_int += interest;
            total_prin += principal;
        }
        let (ti, tp, bal) = (self.norm(total_int)?, self.norm(total_prin)?, self.norm(balance)?);
        self.pv = bal;
        self.n = number::round10(self.n + count);
        self.last_x = count;
        self.stack = [ti, tp, count, self.stack[1]];
        self.t.lift = true;
        Ok(())
    }
}
