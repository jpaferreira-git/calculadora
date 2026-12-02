//! Ícone da janela: o mesmo PNG que o instalador põe no menu do Linux.

use eframe::egui::IconData;

const PNG: &[u8] = include_bytes!("../../packaging/linux/icones/calculadora-financeira-256.png");

pub fn icon() -> IconData {
    eframe::icon_data::from_png_bytes(PNG).expect("o ícone embutido é um PNG válido")
}

#[cfg(test)]
mod tests {
    #[test]
    fn icone_carrega() {
        let icon = super::icon();
        assert_eq!((icon.width, icon.height), (256, 256));
        assert_eq!(icon.rgba.len(), 256 * 256 * 4);
    }
}
