# Calculadora financeira

Calculadora financeira RPN inspirada na HP 12c, escrita em Rust para rodar em
Linux, Windows e macOS.

## Estado

- [x] **Passo 1: núcleo de cálculo** (`calc-core`), sem interface, com testes
- [ ] Passo 2: interface gráfica com egui
- [ ] Passo 3: fidelidade do visor, mensagens de erro e memória contínua
- [ ] Passo 4: executáveis para Linux, Windows e macOS

## O que o núcleo já faz

- Pilha RPN (X, Y, Z, T), ENTER, LSTx, R↓, x⇄y, CLx, CHS, EEX
- Números com 10 dígitos significativos, como a 12c (1 ÷ 3 × 3 = 0,9999999999)
- Visor com FIX 0–9 e notação científica, ponto ou vírgula decimal
- Valor do dinheiro no tempo: n, i, PV, PMT, FV, BEG/END, 12×, 12÷,
  período fracionário com juros simples ou compostos (STO EEX)
- Juros simples (INT), amortização (AMORT) e arredondamento (RND)
- Fluxo de caixa: CFo, CFj, Nj, NPV e IRR
- Títulos: PRICE e YTM
- Depreciação: SL, SOYD e DB
- Datas: DATE e ΔDYS, nos formatos D.MY e M.DY
- Estatística: Σ+, Σ−, x̄, s, ŷ,r, x̂,r, x̄w
- Registradores R0–R9 e R.0–R.9, com STO +, −, ×, ÷
- Mensagens Error 0 a Error 8
- Estado serializável (para a memória contínua)

O modo de programação da 12c (P/R, R/S, GTO etc.) ficou de fora de propósito.

## Como testar

Requer Rust (https://rustup.rs).

```sh
cargo test
```

Os testes em `calc-core/tests/teclas.rs` digitam sequências de teclas como as
do manual e conferem o visor, por exemplo:

```rust
let mut calc = Calculator::new();
calc.run("30 12× 6 12÷ 100000 PV 0 FV PMT").unwrap();
assert_eq!(calc.display().text, "-599.55");
```

## Licença

MIT
