use serde::{Deserialize, Serialize};

/// As 39 teclas físicas, nomeadas pela função principal (branca).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Key {
    // Linha 1
    N, I, Pv, Pmt, Fv, Chs, D7, D8, D9, Div,
    // Linha 2
    Yx, Recip, PctT, DeltaPct, Pct, Eex, D4, D5, D6, Mul,
    // Linha 3
    Rs, Sst, RollDown, Swap, Clx, Enter, D1, D2, D3, Sub,
    // Linha 4
    On, F, G, Sto, Rcl, D0, Dot, SigmaPlus, Add,
}

/// Textos impressos na tecla: dourado (acima, com f), branco (na tecla)
/// e azul (na face inferior, com g).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyLabels {
    pub gold: &'static str,
    pub primary: &'static str,
    pub blue: &'static str,
}

/// Disposição do teclado: 4 linhas × 10 colunas. A tecla ENTER ocupa a
/// coluna 6 das linhas 3 e 4, por isso a posição (3, 5) é `None`.
pub const LAYOUT: [[Option<Key>; 10]; 4] = {
    use Key::*;
    [
        [Some(N), Some(I), Some(Pv), Some(Pmt), Some(Fv), Some(Chs), Some(D7), Some(D8), Some(D9), Some(Div)],
        [Some(Yx), Some(Recip), Some(PctT), Some(DeltaPct), Some(Pct), Some(Eex), Some(D4), Some(D5), Some(D6), Some(Mul)],
        [Some(Rs), Some(Sst), Some(RollDown), Some(Swap), Some(Clx), Some(Enter), Some(D1), Some(D2), Some(D3), Some(Sub)],
        [Some(On), Some(F), Some(G), Some(Sto), Some(Rcl), None, Some(D0), Some(Dot), Some(SigmaPlus), Some(Add)],
    ]
};

impl Key {
    pub fn digit(self) -> Option<u8> {
        use Key::*;
        Some(match self {
            D0 => 0, D1 => 1, D2 => 2, D3 => 3, D4 => 4,
            D5 => 5, D6 => 6, D7 => 7, D8 => 8, D9 => 9,
            _ => return None,
        })
    }

    pub fn from_digit(d: u8) -> Option<Key> {
        use Key::*;
        Some(match d {
            0 => D0, 1 => D1, 2 => D2, 3 => D3, 4 => D4,
            5 => D5, 6 => D6, 7 => D7, 8 => D8, 9 => D9,
            _ => return None,
        })
    }

    pub fn labels(self) -> KeyLabels {
        use Key::*;
        let (gold, primary, blue) = match self {
            N => ("AMORT", "n", "12×"),
            I => ("INT", "i", "12÷"),
            Pv => ("NPV", "PV", "CFo"),
            Pmt => ("RND", "PMT", "CFj"),
            Fv => ("IRR", "FV", "Nj"),
            Chs => ("", "CHS", "DATE"),
            D7 => ("", "7", "BEG"),
            D8 => ("", "8", "END"),
            D9 => ("", "9", "MEM"),
            Div => ("", "÷", ""),
            Yx => ("PRICE", "yˣ", "√x"),
            Recip => ("YTM", "1/x", "eˣ"),
            PctT => ("SL", "%T", "LN"),
            DeltaPct => ("SOYD", "Δ%", "FRAC"),
            Pct => ("DB", "%", "INTG"),
            Eex => ("", "EEX", "ΔDYS"),
            D4 => ("", "4", "D.MY"),
            D5 => ("", "5", "M.DY"),
            D6 => ("", "6", "x̄w"),
            Mul => ("", "×", "x²"),
            Rs => ("P/R", "R/S", "PSE"),
            Sst => ("Σ", "SST", "BST"),
            RollDown => ("PRGM", "R↓", "GTO"),
            Swap => ("FIN", "x≷y", "x≤y"),
            Clx => ("REG", "CLx", "x=0"),
            Enter => ("PREFIX", "ENTER", ""),
            D1 => ("", "1", "x̂,r"),
            D2 => ("", "2", "ŷ,r"),
            D3 => ("", "3", "n!"),
            Sub => ("", "−", ""),
            On => ("", "ON", ""),
            F => ("", "f", ""),
            G => ("", "g", ""),
            Sto => ("", "STO", ""),
            Rcl => ("", "RCL", ""),
            D0 => ("", "0", "x̄"),
            Dot => ("", "·", "s"),
            SigmaPlus => ("", "Σ+", "Σ−"),
            Add => ("", "+", "LSTx"),
        };
        KeyLabels { gold, primary, blue }
    }

    /// Converte o nome de uma tecla (como escrito nos exemplos do manual)
    /// na sequência de teclas físicas. Aceita funções com f ou g pelo nome,
    /// por exemplo `"AMORT"` vira `[F, N]` e `"CFj"` vira `[G, Pmt]`.
    pub fn parse_name(name: &str) -> Option<Vec<Key>> {
        use Key::*;
        let primary = match name {
            "n" => Some(N), "i" => Some(I), "PV" => Some(Pv), "PMT" => Some(Pmt), "FV" => Some(Fv),
            "CHS" => Some(Chs), "÷" | "/" => Some(Div), "y^x" | "yx" => Some(Yx), "1/x" => Some(Recip),
            "%T" => Some(PctT), "Δ%" | "D%" => Some(DeltaPct), "%" => Some(Pct), "EEX" => Some(Eex),
            "×" | "*" | "x" => Some(Mul), "R/S" => Some(Rs), "SST" => Some(Sst),
            "R↓" | "RDN" => Some(RollDown), "x<>y" | "x≷y" | "XY" => Some(Swap),
            "CLx" | "CLX" => Some(Clx), "ENTER" => Some(Enter), "-" | "−" => Some(Sub),
            "ON" => Some(On), "f" => Some(F), "g" => Some(G), "STO" => Some(Sto), "RCL" => Some(Rcl),
            "." | "," => Some(Dot), "Σ+" | "S+" => Some(SigmaPlus), "+" => Some(Add),
            _ => None,
        };
        if let Some(k) = primary {
            return Some(vec![k]);
        }
        if name.len() == 1
            && let Some(d) = name.chars().next().and_then(|c| c.to_digit(10)) {
                return Key::from_digit(d as u8).map(|k| vec![k]);
            }
        let shifted = match name {
            "AMORT" => (F, N), "INT" => (F, I), "NPV" => (F, Pv), "RND" => (F, Pmt), "IRR" => (F, Fv),
            "PRICE" => (F, Yx), "YTM" => (F, Recip), "SL" => (F, PctT), "SOYD" => (F, DeltaPct),
            "DB" => (F, Pct), "CLEARΣ" | "CLEAR_SIGMA" => (F, Sst), "CLEAR_FIN" | "FIN" => (F, Swap),
            "CLEAR_REG" | "REG" => (F, Clx), "PREFIX" => (F, Enter), "SCI" => (F, Dot),
            "12×" | "12x" => (G, N), "12÷" | "12/" => (G, I), "CFo" | "CF0" => (G, Pv),
            "CFj" => (G, Pmt), "Nj" => (G, Fv), "DATE" => (G, Chs), "BEG" => (G, D7),
            "END" => (G, D8), "√x" | "SQRT" => (G, Yx), "e^x" | "EXP" => (G, Recip),
            "LN" => (G, PctT), "FRAC" => (G, DeltaPct), "INTG" => (G, Pct),
            "ΔDYS" | "DDYS" => (G, Eex), "D.MY" => (G, D4), "M.DY" => (G, D5),
            "x̄w" | "XW" => (G, D6), "x²" | "X2" => (G, Mul), "x̂,r" | "XHAT" => (G, D1),
            "ŷ,r" | "YHAT" => (G, D2), "n!" => (G, D3), "x̄" | "MEAN" => (G, D0),
            "s" => (G, Dot), "Σ-" | "Σ−" | "S-" => (G, SigmaPlus), "LSTx" | "LSTX" => (G, Add),
            _ => {
                // FIX n escrito como "FIX2"
                if let Some(d) = name.strip_prefix("FIX").and_then(|s| s.parse::<u8>().ok()) {
                    return Key::from_digit(d).map(|k| vec![F, k]);
                }
                return None;
            }
        };
        Some(vec![shifted.0, shifted.1])
    }

    /// Converte uma sequência como `"10000 PV 1 i 300 CHS PMT"` em teclas.
    /// Números são digitados dígito a dígito.
    pub fn parse_sequence(seq: &str) -> Result<Vec<Key>, String> {
        let mut keys = Vec::new();
        for token in seq.split_whitespace() {
            if let Some(ks) = Key::parse_name(token) {
                keys.extend(ks);
                continue;
            }
            let is_number = token.chars().all(|c| c.is_ascii_digit() || c == '.')
                && token.chars().any(|c| c.is_ascii_digit());
            if is_number {
                for c in token.chars() {
                    keys.push(if c == '.' { Key::Dot } else { Key::from_digit(c.to_digit(10).unwrap() as u8).unwrap() });
                }
                continue;
            }
            return Err(format!("tecla desconhecida: {token}"));
        }
        Ok(keys)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_tem_39_teclas() {
        let n = LAYOUT.iter().flatten().filter(|k| k.is_some()).count();
        assert_eq!(n, 39);
    }

    #[test]
    fn sequencia() {
        let ks = Key::parse_sequence("12.5 ENTER AMORT CFj").unwrap();
        assert_eq!(ks, vec![Key::D1, Key::D2, Key::Dot, Key::D5, Key::Enter, Key::F, Key::N, Key::G, Key::Pmt]);
    }
}
