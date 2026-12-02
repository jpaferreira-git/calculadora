// Esconde o console no Windows em builds de release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod fonts;
mod icon;
mod lcd;
mod modern;

use std::path::PathBuf;

use app::{CalcApp, FACE, Screenshot, Theme};

fn parse_args() -> Option<Screenshot> {
    let mut args = std::env::args().skip(1);
    let mut shot: Option<Screenshot> = None;
    let mut keys = None;
    let mut theme = None;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--screenshot" => shot = args.next().map(|p| Screenshot { path: PathBuf::from(p), ..Default::default() }),
            "--keys" => keys = args.next(),
            "--visual" => theme = args.next().and_then(|n| Theme::from_name(&n)),
            _ => {}
        }
    }
    shot.map(|s| Screenshot { keys, theme, ..s })
}

fn main() -> eframe::Result {
    let screenshot = parse_args();
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Calculadora Financeira")
            .with_app_id("calculadora-financeira")
            .with_inner_size(FACE)
            .with_min_inner_size(FACE * 0.5)
            .with_icon(icon::icon()),
        ..Default::default()
    };
    eframe::run_native(
        "Calculadora Financeira",
        options,
        Box::new(move |cc| {
            fonts::install(&cc.egui_ctx);
            Ok(Box::new(CalcApp::new(cc.storage, screenshot)))
        }),
    )
}
