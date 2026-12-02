#![allow(clippy::approx_constant)] // valores de 10 dígitos, de propósito
//! Testes de ponta a ponta: digitam sequências de teclas como no manual e
//! conferem o visor e os registradores.

use calc_core::{CalcError, Calculator, DisplayMode};

fn calc(seq: &str) -> Calculator {
    let mut c = Calculator::new();
    c.run(seq).unwrap();
    c
}

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "esperado {b}, obtido {a}");
}

// ---------- Pilha RPN ----------

#[test]
fn soma_rpn() {
    let c = calc("3 ENTER 4 +");
    assert_eq!(c.x(), 7.0);
    assert_eq!(c.display().text, "7.00");
}

#[test]
fn enter_duplica_e_numero_seguinte_sobrescreve() {
    let c = calc("5 ENTER 6");
    assert_eq!(c.stack, [6.0, 5.0, 0.0, 0.0]);
    let c = calc("5 ENTER ×");
    assert_eq!(c.x(), 25.0);
}

#[test]
fn expressao_encadeada() {
    // (3 + 4) × (5 + 6) = 77
    let c = calc("3 ENTER 4 + 5 ENTER 6 + ×");
    assert_eq!(c.x(), 77.0);
}

#[test]
fn t_se_repete_ao_descer() {
    // Com 2 em todos os níveis, × repetido eleva ao quadrado sucessivamente.
    let c = calc("2 ENTER ENTER ENTER × × ×");
    assert_eq!(c.x(), 16.0);
}

#[test]
fn rolar_e_trocar() {
    let c = calc("1 ENTER 2 ENTER 3 ENTER 4 R↓");
    assert_eq!(c.stack, [3.0, 2.0, 1.0, 4.0]);
    let c = calc("1 ENTER 2 x<>y");
    assert_eq!(c.stack[..2], [1.0, 2.0]);
}

#[test]
fn clx_e_lastx() {
    let c = calc("5 ENTER 3 + LSTx");
    assert_eq!(c.stack[..2], [3.0, 8.0]);
    let c = calc("5 ENTER 3 CLx 4 +");
    assert_eq!(c.x(), 9.0);
}

#[test]
fn chs_e_eex() {
    let c = calc("1.5 EEX 3 CHS");
    assert_eq!(c.x(), 0.0015);
    assert_eq!(c.display().text, "1.5 -03");
    let c = calc("2 CHS ENTER 3 ×");
    assert_eq!(c.x(), -6.0);
}

#[test]
fn porcentagens() {
    let c = calc("200 ENTER 15 %");
    assert_eq!(c.stack[..2], [30.0, 200.0]);
    let c = calc("80 ENTER 100 Δ%");
    assert_eq!(c.x(), 25.0);
    let c = calc("200 ENTER 50 %T");
    assert_eq!(c.x(), 25.0);
}

#[test]
fn funcoes_matematicas() {
    close(calc("2 √x").x(), 1.414213562, 0.0);
    close(calc("1 e^x").x(), 2.718281828, 0.0);
    close(calc("10 LN").x(), 2.302585093, 0.0);
    assert_eq!(calc("2 ENTER 10 y^x").x(), 1024.0);
    assert_eq!(calc("5 n!").x(), 120.0);
    assert_eq!(calc("4 1/x").x(), 0.25);
    assert_eq!(calc("3.75 INTG").x(), 3.0);
    assert_eq!(calc("3.75 FRAC").x(), 0.75);
    assert_eq!(calc("12 x²").x(), 144.0);
}

#[test]
fn dez_digitos() {
    let c = calc("1 ENTER 3 ÷ 3 ×");
    assert_eq!(c.x(), 0.9999999999);
}

// ---------- Visor ----------

#[test]
fn modos_do_visor() {
    let mut c = calc("2 ENTER 3 ÷");
    assert_eq!(c.display().text, "0.67");
    c.run("FIX4").unwrap();
    assert_eq!(c.display().text, "0.6667");
    c.run("SCI").unwrap();
    assert_eq!(c.display().text, "6.666667 -01");
    c.run("FIX9").unwrap();
    assert_eq!(c.display().text, "0.666666667");
    assert_eq!(c.mode, DisplayMode::Fix(9));
}

#[test]
fn digitacao_aparece_com_separadores() {
    let c = calc("1234567");
    assert_eq!(c.display().text, "1,234,567.");
    let mut c = calc("1234.5");
    c.toggle_decimal_separator();
    assert_eq!(c.display().text, "1.234,5");
}

#[test]
fn prefix_mostra_mantissa() {
    let c = calc("2 ENTER 3 ÷ PREFIX");
    assert_eq!(c.display().text, "6666666667");
}

#[test]
fn indicadores() {
    let c = calc("BEG D.MY f");
    let a = c.display().annunciators;
    assert!(a.begin && a.dmy && a.f && !a.g);
}

// ---------- Erros ----------

#[test]
fn divisao_por_zero_mostra_erro_e_nao_altera_pilha() {
    let mut c = calc("5 ENTER 0 ÷");
    assert_eq!(c.display().text, "Error 0");
    assert_eq!(c.error(), Some(CalcError::Math));
    c.run("1").unwrap(); // qualquer tecla apaga a mensagem
    assert_eq!(c.error(), None);
    assert_eq!(c.stack[..2], [0.0, 5.0]);
}

#[test]
fn estouro_pisca() {
    let c = calc("10 ENTER 99 y^x 100 ×");
    assert!(c.display().blinking);
    assert_eq!(c.x(), 9.999999999e99);
}

// ---------- Memória ----------

#[test]
fn sto_rcl_e_aritmetica() {
    let c = calc("100 STO 1 25 STO + 1 2 STO × 1 RCL 1");
    assert_eq!(c.x(), 250.0);
    let c = calc("7 STO . 3 CLx RCL . 3");
    assert_eq!(c.x(), 7.0);
    assert_eq!(c.regs[13], 7.0);
}

// ---------- TVM ----------

#[test]
fn financiamento_imobiliario() {
    let c = calc("30 12× 6 12÷ 100000 PV 0 FV PMT");
    assert_eq!(c.display().text, "-599.55");
    assert_eq!(c.n, 360.0);
    assert_eq!(c.i, 0.5);
}

#[test]
fn tecla_financeira_duas_vezes_calcula() {
    // Depois de guardar um valor, a tecla seguinte calcula.
    let c = calc("8 i 5000 CHS PV 10000 FV n");
    assert_eq!(c.x(), 10.0);
    // Digitar um número antes faz a tecla guardar.
    let c = calc("8 i 5000 CHS PV 10000 FV 7 n");
    assert_eq!(c.n, 7.0);
    assert_eq!(c.x(), 7.0);
}

#[test]
fn calcula_taxa() {
    let c = calc("360 n 100000 PV 599.55 CHS PMT 0 FV i");
    close(c.i, 0.4999993193, 1e-9);
}

#[test]
fn modo_begin() {
    let c = calc("BEG 12 n 1 i 1000 CHS PMT FV");
    close(c.fv, 12809.33, 0.005);
}

#[test]
fn erro_5_sem_solucao() {
    let c = calc("10 n 1000 PV 2000 FV i");
    assert_eq!(c.display().text, "Error 5");
}

#[test]
fn limpar_financeiros() {
    let c = calc("10 n 5 i FIN");
    assert_eq!((c.n, c.i), (0.0, 0.0));
}

#[test]
fn juros_simples() {
    // 60 dias a 7% a.a. sobre 450.
    let mut c = calc("60 n 7 i 450 CHS PV INT");
    assert_eq!(c.display().text, "5.25");
    c.run("+").unwrap();
    assert_eq!(c.display().text, "455.25");
    let c = calc("60 n 7 i 450 CHS PV INT R↓ x<>y");
    close(c.x(), 5.178082192, 0.0);
}

#[test]
fn amortizacao() {
    // Financiamento de 50.000 a 13,25% a.a., prestação de 573,35 por mês.
    // Valores de referência calculados à parte, com juros de cada mês
    // arredondados para 2 casas (FIX 2).
    let mut c = calc("13.25 12÷ 50000 PV 573.35 CHS PMT 12 AMORT");
    assert_eq!(c.display().text, "-6,608.89");
    assert_eq!(c.y(), -271.31);
    assert_eq!(c.z(), 12.0);
    assert_eq!(c.pv, 49_728.69);
    assert_eq!(c.n, 12.0);
    c.run("12 AMORT").unwrap();
    close(c.x() + c.y(), -573.35 * 12.0, 1e-9);
    assert_eq!(c.n, 24.0);
}

// ---------- Fluxo de caixa ----------

#[test]
fn npv_e_irr_pelas_teclas() {
    let mut c = calc("1000 CHS CFo 300 CFj 4 Nj 10 i NPV");
    close(c.x(), -49.0403661, 1e-7);
    assert_eq!(c.pv, c.x());
    c.run("IRR").unwrap();
    close(c.x(), 7.713847, 1e-6);
    assert_eq!(c.i, c.x());
    assert_eq!(c.n, 1.0);
}

#[test]
fn irr_sem_mudanca_de_sinal() {
    let c = calc("100 CFo 200 CFj IRR");
    assert_eq!(c.display().text, "Error 7");
}

#[test]
fn rcl_fluxos() {
    let c = calc("100 CHS CFo 10 CFj 20 CFj 3 Nj RCL Nj");
    assert_eq!(c.x(), 3.0);
    let c = calc("100 CHS CFo 10 CFj 20 CFj RCL CFj");
    assert_eq!(c.x(), 20.0);
    assert_eq!(c.n, 1.0);
}

// ---------- Datas ----------

#[test]
fn data_futura() {
    let c = calc("M.DY 6.142004 ENTER 120 DATE");
    assert_eq!(c.x(), 10.122004);
    // 12 de outubro de 2004 foi uma terça-feira (2).
    assert_eq!(c.display().text, "10.12.2004  2");
}

#[test]
fn data_no_formato_brasileiro() {
    let c = calc("D.MY 2.122026 ENTER 30 DATE");
    assert_eq!(c.x(), 1.012027);
    // 1 de janeiro de 2027 é uma sexta-feira (5).
    assert_eq!(c.display().text, "1.01.2027  5");
}

#[test]
fn diferenca_de_dias() {
    let c = calc("6.032003 ENTER 10.142004 ΔDYS");
    assert_eq!(c.x(), 499.0);
    assert_eq!(c.y(), 491.0);
}

#[test]
fn data_invalida() {
    let c = calc("2.302024 ENTER 1 DATE");
    assert_eq!(c.display().text, "Error 8");
}

// ---------- Estatística ----------

#[test]
fn estatistica() {
    let mut c = calc("3 ENTER 2 Σ+ 5 ENTER 4 Σ+ 7 ENTER 6 Σ+ 9 ENTER 8 Σ+");
    assert_eq!(c.x(), 4.0);
    c.run("x̄").unwrap();
    assert_eq!(c.stack[..2], [5.0, 6.0]);
    c.run("s").unwrap();
    close(c.x(), 2.581988897, 0.0);
    c.run("10 ŷ,r").unwrap();
    assert_eq!(c.x(), 11.0);
    assert_eq!(c.y(), 1.0);
    c.run("Σ- CLEARΣ").unwrap();
    assert_eq!(c.regs[1], 0.0);
}

#[test]
fn media_ponderada() {
    // Preço ENTER quantidade Σ+
    let c = calc("10 ENTER 2 Σ+ 20 ENTER 3 Σ+ XW");
    assert_eq!(c.x(), 16.0);
}

#[test]
fn estatistica_sem_dados() {
    assert_eq!(calc("x̄").display().text, "Error 2");
}

// ---------- Depreciação e títulos ----------

#[test]
fn depreciacao_linear_pelas_teclas() {
    let c = calc("10000 PV 500 FV 5 n 2 SL");
    assert_eq!(c.stack[..2], [1900.0, 5700.0]);
}

#[test]
fn titulo_ao_par() {
    let c = calc("M.DY 6 i 6 PMT 6.152020 ENTER 6.152030 PRICE");
    close(c.x(), 100.0, 1e-9);
    assert_eq!(c.y(), 0.0);
}

// ---------- Memória contínua ----------

#[test]
fn estado_salvo_e_restaurado() {
    let c = calc("FIX4 BEG 42 STO 5 360 n 1.5 i");
    let json = serde_json::to_string(&c).unwrap();
    let d: Calculator = serde_json::from_str(&json).unwrap();
    assert_eq!(d.regs[5], 42.0);
    assert_eq!((d.n, d.i), (360.0, 1.5));
    assert!(d.begin);
    assert_eq!(d.display().text, "1.5000");
}

// ---------- Copiar e colar ----------

#[test]
fn colar_valor_respeita_a_pilha() {
    let mut c = calc("5 ENTER");
    c.input_value(2.5);
    assert_eq!(c.stack[..2], [2.5, 5.0]);
    c.run("+").unwrap();
    assert_eq!(c.x(), 7.5);
    // Depois de colar, a tecla financeira guarda o valor.
    c.input_value(360.0);
    c.run("n").unwrap();
    assert_eq!(c.n, 360.0);
}

#[test]
fn texto_para_copiar() {
    let mut c = calc("2 ENTER 3 ÷");
    assert_eq!(c.x_text(), "0.6666666667");
    c.toggle_decimal_separator();
    assert_eq!(c.x_text(), "0,6666666667");
    let c = calc("1 EEX 20");
    assert_eq!(c.x_text(), "1e20");
}

#[test]
fn estado_antigo_sem_campos_novos() {
    let c: Calculator = serde_json::from_str(r#"{"n": 12}"#).unwrap();
    assert_eq!(c.n, 12.0);
    assert_eq!(c.mode, DisplayMode::Fix(2));
}
