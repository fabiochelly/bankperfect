//! BankPerfect — interface graphique (egui).

mod about_ui;
mod alt_code;
mod app;
mod archive_ui;
pub mod bank_logo;
mod bank_sync_ui;
mod budget_ui;
mod calculator;
mod caret;
mod categorize_ui;
mod category_icons;
mod charts_ui;
mod command_palette;
mod commands;
pub mod crash;
mod currency_ui;
mod dashboard;
mod datepicker;
mod dialogs;
mod disk_sync;
mod document;
mod editor;
mod ext_ui;
mod extensions;
mod file_picker;
mod files_ui;
mod filters_ui;
mod format;
pub mod graphics;
mod grid;
mod help_ui;
mod import_ui;
mod islands;
mod license;
mod license_ui;
mod loan_ui;
pub mod logo;
mod manage_ui;
mod menu;
mod notes;
mod options_ui;
pub mod portable;
mod profiler;
mod protection_ui;
mod quotes_ui;
mod reports_ui;
mod river;
mod rules_ui;
mod scheduler_ui;
mod settings;
mod sidebar;
mod smart_tack_ui;
mod spreadsheet;
mod statement_pdf;
pub mod theme;
mod tools;
mod transfer_ui;
mod ui_kit;

pub use app::BankPerfectApp;
pub use grid::HiddenColumns;
pub use settings::Settings;

/// Le fond translucide est-il demandé dans les réglages (à lire avant de
/// créer la fenêtre, qui doit alors avoir une surface transparente) ?
pub fn translucent_window_setting() -> bool {
    settings::Settings::load().translucent()
}

/// Taille et position de la fenêtre à la dernière fermeture (réglages,
/// donc sur la clé en mode portable), en points sans le zoom de
/// l'interface. Sous Wayland, le compositeur place lui-même les fenêtres :
/// seule la taille est reprise.
pub fn saved_window_geometry() -> (Option<egui::Pos2>, Option<egui::Vec2>) {
    let settings = settings::Settings::load();
    let pos = settings
        .saved_window_pos()
        .filter(|_| std::env::var_os("WAYLAND_DISPLAY").is_none());
    (pos, settings.saved_window_size())
}
