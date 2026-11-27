use eframe::egui;
use rust_processa_erp::ui::ErpApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([960.0, 620.0]),
        ..Default::default()
    };
    eframe::run_native(
        "RustProcessaERP",
        options,
        Box::new(|_cc| Ok(Box::new(ErpApp::default()))),
    )
}
