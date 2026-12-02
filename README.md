# Calculadora financeira

Calculadora financeira RPN inspirada na HP 12c, escrita em Rust para rodar em
Linux, Windows e macOS.

| Visual clássico | Visual moderno |
| --- | --- |
| ![Visual clássico](docs/captura.png) | ![Visual moderno](docs/captura-moderno.png) |

## Estado

- [x] **Passo 1: núcleo de cálculo** (`calc-core`), sem interface, com testes
- [x] **Passo 2: interface gráfica** (`calculadora-app`), com egui
- [x] **Passo 3: memória contínua**, copiar e colar, ícone da janela
- [x] **Passo 4: executáveis** para Linux, Windows e macOS, gerados pelo GitHub

## O que o núcleo já faz

- Pilha RPN (X, Y, Z, T), ENTER, LSTx, R↓, x≷y, CLx, CHS, EEX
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

## Baixar e instalar

Os executáveis ficam na página
[Releases](https://github.com/jpaferreira-git/calculadora/releases).

**Linux**: baixe `calculadora-linux-x86_64.tar.gz` e rode:

```sh
tar xzf calculadora-linux-x86_64.tar.gz
cd calculadora-linux-x86_64
./instalar.sh
```

Isso copia o programa para `~/.local/bin` e põe "Calculadora Financeira", com
ícone, no menu de aplicativos. Também dá para rodar direto com `./calculadora`.

**Windows**: baixe `calculadora-windows-x86_64.zip`, extraia e abra
`calculadora.exe`.

**macOS** (Apple Silicon): baixe `calculadora-macos-arm64.tar.gz`, extraia e
abra `calculadora` (na primeira vez, clique com o botão direito e escolha
Abrir, porque o programa não é assinado).

Para publicar uma nova versão, crie uma tag `v*` (por exemplo `v0.1.0`): o
GitHub compila para os três sistemas e cria a Release sozinho.

## Rodar a partir do código

Requer Rust (https://rustup.rs).

```sh
cargo run --release -p calculadora-app
```

Dá para clicar nas teclas ou usar o teclado do computador (F1 mostra a lista):

| Tecla do computador | Na calculadora |
| --- | --- |
| 0–9, `.` ou `,` | dígitos e ponto decimal |
| Enter | ENTER |
| `+ - * /` | operações |
| Backspace | CLx |
| `f`, `g` | teclas de prefixo |
| `n i p m v` | n, i, PV, PMT, FV |
| `c`, `e` | CHS, EEX |
| `s`, `r` | STO, RCL |
| `x`, `d` | x≷y, R↓ |
| `%`, `^` | %, yˣ |
| Esc | cancela f, g, STO ou RCL |

| Ctrl+C, Ctrl+V | copia o número do visor, cola um número |
| F2 | troca entre o visual clássico e o moderno |

Clique em ON para ligar e desligar. Com o botão direito em ON você troca
entre ponto e vírgula decimal.

### Visual

Há dois visuais: o **clássico**, inspirado na calculadora original, e o
**moderno**, escuro e plano, que mostra também os registradores T, Z e Y da
pilha. Troque pelo botão no canto superior direito ("Visual moderno" ou
"Visual clássico"), pela tecla F2 ou pelo menu do botão direito em ON. A
escolha fica salva.

### Memória contínua

Como na calculadora original, nada se perde ao fechar a janela: pilha,
registradores, valores financeiros, fluxos de caixa, modo do visor, BEGIN,
D.MY e separador decimal ficam salvos. No Linux o arquivo fica em
`~/.local/share/calculadora-financeira/app.ron`. Para zerar tudo, use
f CLEAR REG.

## Como testar

```sh
cargo test
```

Para gerar uma captura de tela depois de digitar uma sequência de teclas:

```sh
cargo run -p calculadora-app -- --screenshot captura.png --keys "360 n 0.5 i 100000 PV PMT"
cargo run -p calculadora-app -- --screenshot moderno.png --visual moderno
```

Os testes em `calc-core/tests/teclas.rs` digitam sequências de teclas como as
do manual e conferem o visor, por exemplo:

```rust
let mut calc = Calculator::new();
calc.run("30 12× 6 12÷ 100000 PV 0 FV PMT").unwrap();
assert_eq!(calc.display().text, "-599.55");
```

## Licença

MIT. As fontes em `calculadora-app/assets/fonts` têm licenças próprias
(SIL OFL para Liberation Sans, licença Bitstream Vera/DejaVu para DejaVu Sans),
incluídas na mesma pasta.
