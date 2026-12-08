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
pub use settings::Settings;

/// Le fond translucide est-il demandé dans les réglages (à lire avant de
/// créer la fenêtre, qui doit alors avoir une surface transparente) ?
pub fn translucent_window_setting() -> bool {
    settings::Settings::load().translucent()
}

/// Fichier où eframe retient la taille et la position de la fenêtre d'une
/// session à l'autre (dans le dossier de configuration, donc sur la clé en
/// mode portable).
pub fn window_state_file() -> Option<std::path::PathBuf> {
    settings::config_file("fenetre.ron")
}
