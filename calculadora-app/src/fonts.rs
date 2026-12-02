//! Fontes embutidas: Liberation Sans (parecida com a Helvetica das teclas da
//! 12c) e DejaVu Sans como reserva para símbolos como ≷.

use std::sync::Arc;

use eframe::egui::{Context, FontData, FontDefinitions, FontFamily};

pub const BOLD: &str = "negrito";

pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add("liberation", include_bytes!("../assets/fonts/LiberationSans-Regular.ttf"));
    add("liberation-bold", include_bytes!("../assets/fonts/LiberationSans-Bold.ttf"));
    add("dejavu-bold", include_bytes!("../assets/fonts/DejaVuSans-Bold.ttf"));

    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    proportional.insert(0, "liberation".to_owned());
    proportional.insert(1, "dejavu-bold".to_owned());
    fonts
        .families
        .insert(FontFamily::Name(BOLD.into()), vec!["liberation-bold".to_owned(), "dejavu-bold".to_owned()]);
    ctx.set_fonts(fonts);
}
