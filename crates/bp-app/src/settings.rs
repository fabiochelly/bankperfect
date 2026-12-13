//! Réglages de l'application, enregistrés en JSON dans le dossier de
//! configuration du système (`~/.config/bankperfect/reglages.json` sous Linux),
//! ou à côté du programme en mode portable ([`crate::portable`]).

use std::path::PathBuf;

use bp_core::i18n::{self, Lang};
use serde::{Deserialize, Serialize};

const MAX_RECENT: usize = 10;

/// Bornes de la taille du texte (zoom de l'interface).
pub const TEXT_SCALE: std::ops::RangeInclusive<f32> = 0.7..=2.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Langue de l'interface (`fr`, `en`) ; `None` : celle du système.
    pub language: Option<String>,
    /// « sombre », « clair » ou « système ».
    pub theme: String,
    /// Thème utilisé en mode sombre (identifiant, voir `theme::THEMES`).
    pub dark_theme: String,
    /// Thème utilisé en mode clair.
    pub light_theme: String,
    /// Dossier des sauvegardes `.bp0` (défaut : dossier de données du système).
    pub backup_dir: Option<PathBuf>,
    /// Nombre de sauvegardes gardées par fichier.
    pub backup_keep: usize,
    /// Fichiers ouverts récemment, le plus récent en premier.
    pub recent_files: Vec<PathBuf>,
    /// Fond de fenêtre translucide et flouté par le compositeur (`None` :
    /// actif par défaut sous Linux seulement).
    pub translucent: Option<bool>,
    /// Verrouiller les lignes rapprochées.
    pub lock_reconciled: bool,
    pub show_balance_panel: bool,
    /// Panneau des comptes à gauche ; masqué, le nom du compte devient un
    /// sélecteur au-dessus des soldes.
    pub show_accounts_panel: bool,
    pub show_forecast: bool,
    /// Soldes en trois cartes plutôt qu'en équation.
    pub balance_cards: bool,
    /// Ligne des filtres de colonnes ouverte sous les en-têtes de la grille.
    pub show_column_filters: bool,
    /// Courbe du solde derrière la colonne Solde de la grille.
    pub balance_river: bool,
    /// Colonne de pointage entre Montant et Solde plutôt qu'en tête de ligne.
    pub tack_after_amount: bool,
    /// Soldes affichés dans le panneau des comptes.
    pub sidebar_balances: bool,
    /// Colonne Solde de la grille.
    pub balance_column: bool,
    /// Autres colonnes masquées de la grille (tous les fichiers).
    pub hidden_columns: crate::grid::HiddenColumns,
    /// Cacher les lignes inutiles : rapprochées et antérieures au mois
    /// courant.
    pub hide_old_lines: bool,
    /// Fenêtre agrandie à la fermeture : rouverte agrandie.
    pub window_maximized: bool,
    /// Position du coin de la fenêtre et taille de sa zone intérieure, en
    /// points de l'écran (sans le zoom de l'interface), à la dernière
    /// fermeture hors agrandissement. Le zoom est exclu : eframe le
    /// mélangeait à la taille retenue, et une fenêtre zoomée à 95 %
    /// grandissait de 5 % à chaque lancement.
    pub window_pos: Option<[f32; 2]>,
    pub window_size: Option<[f32; 2]>,
    /// Dernier compte affiché de chaque fichier : (guid du fichier, uid du
    /// compte), le plus récent en tête.
    pub last_accounts: Vec<(String, String)>,
    /// Commandes épinglées depuis la palette (`Command::pin_id`), affichées
    /// en icônes dans la barre de menus.
    pub pinned_commands: Vec<String>,
    /// Flèches haut et bas aux extrémités de la barre de défilement de la
    /// liste des opérations, barre toujours visible.
    pub scrollbar_arrows: bool,
    /// Chemin complet du fichier dans le titre de la fenêtre.
    pub full_path_in_title: bool,
    /// Certificat de licence signé par le serveur (voir `license`).
    pub license: Option<String>,
    /// Niveaux d'annulation.
    pub max_undo: usize,
    /// Pointage sans rapprochement : une ligne est pointée ou non.
    pub disable_reconcile: bool,
    /// Soldes calculés sur toutes les lignes, même filtrées.
    pub ignore_filter_totals: bool,
    /// Suggestions de tiers pendant la saisie.
    pub autocomplete: bool,
    /// Curseur de texte qui glisse vers sa nouvelle position. Désactivé par
    /// défaut : l'animation gênait des utilisateurs. Nouveau nom de
    /// l'ancien `smooth_caret` (activé par défaut), ignoré à la lecture, pour
    /// que le changement vaille aussi pour les installations existantes.
    pub animated_caret: bool,
    /// Un montant tapé sans virgule est en centimes (1250 → 12,50).
    pub amounts_in_cents: bool,
    /// Après l'ajout d'une opération, le formulaire reste ouvert et vidé.
    pub keep_entry_open: bool,
    /// Saisie dans une barre permanente sous la grille (comme l'ancienne
    /// version) au lieu du panneau de droite.
    pub entry_at_bottom: bool,
    /// Largeur du panneau de saisie, réglée en tirant son bord gauche.
    pub entry_width: f32,
    /// Largeurs des colonnes de la grille, réglées à la souris.
    pub grid_columns: crate::grid::SavedColumns,
    /// Mémoriser la colonne de tri entre deux sessions.
    pub remember_sort: bool,
    pub last_sort: Option<(String, bool)>,
    /// Enregistrer automatiquement à la fermeture, sans demander.
    pub autosave_on_close: bool,
    /// Dossier proposé pour ouvrir et créer les fichiers de comptes.
    pub files_dir: Option<PathBuf>,
    /// Dossier proposé pour les exports (CSV, QIF…).
    pub export_dir: Option<PathBuf>,
    /// Format des dates dans la grille.
    pub date_format: DateFormat,
    /// Taille du texte (zoom de l'interface).
    pub text_scale: f32,
    /// Extensions désactivées (identifiants).
    pub disabled_extensions: Vec<String>,
    /// Catégoriser les opérations importées que les règles laissent sans
    /// catégorie (suggestions sûres seulement).
    pub categorize_on_import: bool,
    /// Pendant la saisie, remplir la catégorie quand la suggestion est sûre.
    pub categorize_in_entry: bool,
    /// Recours à l'IA (API Claude) pour les libellés inconnus, sur demande.
    pub ai_categorize: bool,
    /// Clé d'API Anthropic de l'utilisateur.
    pub ai_api_key: String,
    /// Modèle utilisé (voir `bp_core::categorize::ai::MODELS`).
    pub ai_model: String,
    /// Réglages lus sur disque : seuls ceux-là sont réenregistrés (les tests
    /// partent de réglages par défaut et n'écrivent rien).
    #[serde(skip)]
    persist: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: None,
            theme: "sombre".into(),
            dark_theme: crate::theme::DEFAULT_DARK.into(),
            light_theme: crate::theme::DEFAULT_LIGHT.into(),
            backup_dir: None,
            backup_keep: bp_core::backup::DEFAULT_KEEP,
            recent_files: Vec::new(),
            translucent: None,
            lock_reconciled: false,
            show_balance_panel: true,
            show_accounts_panel: true,
            show_forecast: true,
            balance_cards: false,
            show_column_filters: false,
            balance_river: true,
            tack_after_amount: false,
            sidebar_balances: true,
            balance_column: true,
            hidden_columns: Default::default(),
            hide_old_lines: false,
            window_maximized: false,
            window_pos: None,
            window_size: None,
            last_accounts: Vec::new(),
            pinned_commands: Vec::new(),
            scrollbar_arrows: false,
            full_path_in_title: false,
            license: None,
            max_undo: 30,
            disable_reconcile: false,
            ignore_filter_totals: false,
            autocomplete: true,
            animated_caret: false,
            amounts_in_cents: false,
            keep_entry_open: false,
            entry_at_bottom: false,
            entry_width: 460.0,
            grid_columns: Default::default(),
            remember_sort: false,
            last_sort: None,
            autosave_on_close: false,
            files_dir: None,
            export_dir: None,
            date_format: DateFormat::default(),
            text_scale: 1.0,
            disabled_extensions: Vec::new(),
            categorize_on_import: true,
            categorize_in_entry: true,
            ai_categorize: false,
            ai_api_key: String::new(),
            ai_model: bp_core::categorize::ai::DEFAULT_MODEL.into(),
            persist: false,
        }
    }
}

/// Taille de fenêtre plausible (au moins la taille minimale, moins que
/// n'importe quel écran réel).
pub fn plausible_window_size(size: egui::Vec2) -> bool {
    size.is_finite() && (400.0..=16_384.0).contains(&size.x) && (300.0..=16_384.0).contains(&size.y)
}

/// Position de fenêtre plausible : Windows place une fenêtre réduite en
/// (-32000, -32000).
pub fn plausible_window_pos(pos: egui::Pos2) -> bool {
    pos.is_finite() && pos.x.abs() < 16_000.0 && pos.y.abs() < 16_000.0
}

/// Dossiers de l'application dans le système (hors mode portable).
pub fn system_dirs() -> Option<directories::ProjectDirs> {
    directories::ProjectDirs::from("net", "chelly", "bankperfect")
}

/// Dossier de configuration : `donnees` à côté du programme en mode
/// portable, sinon celui du système.
pub fn config_dir() -> Option<PathBuf> {
    crate::portable::data_dir().or_else(|| system_dirs().map(|d| d.config_dir().to_path_buf()))
}

/// Fichier `name` du dossier de configuration de l'application (profils
/// de crédit, devises…).
pub fn config_file(name: &str) -> Option<PathBuf> {
    config_dir().map(|d| d.join(name))
}

/// Dossier des fichiers temporaires (relevé PDF ouvert dans la visionneuse) :
/// en mode portable, sur la clé plutôt que dans celui du système.
pub fn temp_dir() -> PathBuf {
    crate::portable::data_dir()
        .map(|d| d.join("temporaire"))
        .unwrap_or_else(|| std::env::temp_dir().join("bankperfect"))
}

/// Écrit `json` dans le fichier de configuration `name`.
pub fn write_config_file(name: &str, json: &[u8]) -> Result<(), String> {
    let path = config_file(name).ok_or(bp_core::tr!("dossier de configuration introuvable"))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    bp_core::format_v6::write_atomic(&path, json).map_err(|e| e.to_string())
}

fn settings_path() -> Option<PathBuf> {
    config_file("reglages.json")
}

impl Settings {
    pub fn load() -> Self {
        settings_path()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok())
            .map(|s| Settings { persist: true, ..s }.map_paths(crate::portable::loaded_path))
            .unwrap_or_else(|| Settings {
                persist: true,
                ..Default::default()
            })
    }

    /// Enregistre les réglages ; une erreur n'empêche pas de continuer.
    pub fn save(&self) {
        if !self.persist {
            return;
        }
        let Some(path) = settings_path() else { return };
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let stored = self.clone().map_paths(crate::portable::stored_path);
        if let Ok(json) = serde_json::to_vec_pretty(&stored) {
            let _ = bp_core::format_v6::write_replace(&path, &json);
        }
    }

    /// Dernier compte affiché du fichier `file` (`OpenDoc::settings_key`).
    pub fn last_account(&self, file: &str) -> Option<&str> {
        self.last_accounts
            .iter()
            .find(|(f, _)| f == file)
            .map(|(_, a)| a.as_str())
    }

    /// Retient le compte affiché d'un fichier (100 fichiers au plus).
    pub fn set_last_account(&mut self, file: String, account: String) {
        self.last_accounts.retain(|(f, _)| *f != file);
        self.last_accounts.insert(0, (file, account));
        self.last_accounts.truncate(100);
    }

    /// Taille retenue de la fenêtre, si elle est vraisemblable.
    pub fn saved_window_size(&self) -> Option<egui::Vec2> {
        let [w, h] = self.window_size?;
        plausible_window_size(egui::vec2(w, h)).then(|| egui::vec2(w, h))
    }

    /// Position retenue de la fenêtre, si elle est vraisemblable.
    pub fn saved_window_pos(&self) -> Option<egui::Pos2> {
        let [x, y] = self.window_pos?;
        plausible_window_pos(egui::pos2(x, y)).then(|| egui::pos2(x, y))
    }

    pub fn backup_dir(&self) -> PathBuf {
        self.backup_dir
            .clone()
            .or_else(|| {
                crate::portable::data_dir()
                    .or_else(|| system_dirs().map(|d| d.data_dir().to_path_buf()))
                    .map(|d| d.join(crate::portable::BACKUPS))
            })
            .unwrap_or_else(|| PathBuf::from("sauvegardes"))
    }

    /// Chemins de fichiers et de dossiers des réglages passés par `f`
    /// (relatifs au programme en mode portable, voir [`crate::portable`]).
    fn map_paths(mut self, f: fn(&std::path::Path) -> PathBuf) -> Self {
        let dirs = [
            &mut self.backup_dir,
            &mut self.files_dir,
            &mut self.export_dir,
        ];
        for dir in dirs.into_iter().flatten() {
            *dir = f(dir);
        }
        for file in &mut self.recent_files {
            *file = f(file);
        }
        self
    }

    pub fn remember(&mut self, file: &std::path::Path) {
        let file = file.canonicalize().unwrap_or_else(|_| file.to_path_buf());
        self.recent_files.retain(|f| f != &file);
        self.recent_files.insert(0, file);
        self.recent_files.truncate(MAX_RECENT);
        self.save();
    }

    /// Langue choisie, sinon celle du système (les réglages par défaut des
    /// tests restent en français, quel que soit le système).
    pub fn language(&self) -> Lang {
        self.language
            .as_deref()
            .and_then(Lang::from_code)
            .unwrap_or_else(|| {
                if self.persist {
                    static SYSTEM: std::sync::OnceLock<Lang> = std::sync::OnceLock::new();
                    *SYSTEM.get_or_init(|| {
                        sys_locale::get_locale().map_or(Lang::Fr, |l| Lang::from_locale(&l))
                    })
                } else {
                    Lang::Fr
                }
            })
    }

    pub fn translucent(&self) -> bool {
        self.translucent.unwrap_or(cfg!(target_os = "linux"))
    }

    pub fn theme_preference(&self) -> egui::ThemePreference {
        match self.theme.as_str() {
            "clair" => egui::ThemePreference::Light,
            "système" => egui::ThemePreference::System,
            _ => egui::ThemePreference::Dark,
        }
    }

    pub fn set_theme(&mut self, preference: egui::ThemePreference) {
        self.theme = match preference {
            egui::ThemePreference::Light => "clair",
            egui::ThemePreference::System => "système",
            egui::ThemePreference::Dark => "sombre",
        }
        .into();
        self.save();
    }
}

/// Formats de date proposés pour la grille.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DateFormat {
    /// 31/01/2026
    #[default]
    Long,
    /// 31/01/26
    Short,
    /// sam. 31/01/26
    WithDay,
    /// 31 janv. 2026
    Text,
}

impl DateFormat {
    pub const ALL: [DateFormat; 4] = [
        DateFormat::Long,
        DateFormat::Short,
        DateFormat::WithDay,
        DateFormat::Text,
    ];

    pub fn format(self, date: bp_core::model::Date) -> String {
        use chrono::Datelike;
        let d = date.to_naive();
        match self {
            DateFormat::Long => date.to_string(),
            DateFormat::Short => d.format("%d/%m/%y").to_string(),
            DateFormat::WithDay => format!(
                "{} {}",
                i18n::weekday_abbr(d.weekday().num_days_from_monday() as usize),
                d.format("%d/%m/%y")
            ),
            // « 31 janv. 2026 », « Jan 31, 2026 ».
            DateFormat::Text if i18n::lang() == Lang::En => format!(
                "{} {}, {}",
                i18n::month_abbr_in_date(d.month0() as usize),
                d.day(),
                d.year()
            ),
            DateFormat::Text => format!(
                "{} {} {}",
                d.day(),
                i18n::month_abbr_in_date(d.month0() as usize),
                d.year()
            ),
        }
    }
}

/// Réglages consultés partout sans les faire circuler (dossier d'export,
/// format des dates) ; recopiés depuis les réglages à chaque image.
pub mod shared {
    use std::path::PathBuf;
    use std::sync::Mutex;

    use std::sync::atomic::{AtomicBool, Ordering};

    static STATE: Mutex<(Option<PathBuf>, super::DateFormat)> =
        Mutex::new((None, super::DateFormat::Long));
    static AUTOCOMPLETE: AtomicBool = AtomicBool::new(true);
    static SMOOTH_CARET: AtomicBool = AtomicBool::new(false);
    static CENTS: AtomicBool = AtomicBool::new(false);
    static CATEGORIZE_IMPORT: AtomicBool = AtomicBool::new(true);
    static CATEGORIZE_ENTRY: AtomicBool = AtomicBool::new(true);
    static SCROLL_ARROWS: AtomicBool = AtomicBool::new(false);

    pub fn set(settings: &super::Settings) {
        bp_core::i18n::set_lang(settings.language());
        if let Ok(mut state) = STATE.lock()
            && (state.0 != settings.export_dir || state.1 != settings.date_format)
        {
            *state = (settings.export_dir.clone(), settings.date_format);
        }
        AUTOCOMPLETE.store(settings.autocomplete, Ordering::Relaxed);
        SMOOTH_CARET.store(settings.animated_caret, Ordering::Relaxed);
        CENTS.store(settings.amounts_in_cents, Ordering::Relaxed);
        CATEGORIZE_IMPORT.store(settings.categorize_on_import, Ordering::Relaxed);
        CATEGORIZE_ENTRY.store(settings.categorize_in_entry, Ordering::Relaxed);
        SCROLL_ARROWS.store(settings.scrollbar_arrows, Ordering::Relaxed);
    }

    /// Flèches aux extrémités de la barre de défilement de la grille.
    pub fn scrollbar_arrows() -> bool {
        SCROLL_ARROWS.load(Ordering::Relaxed)
    }

    /// Catégoriser les opérations importées.
    pub fn categorize_on_import() -> bool {
        CATEGORIZE_IMPORT.load(Ordering::Relaxed)
    }

    /// Remplir la catégorie pendant la saisie quand la suggestion est sûre.
    pub fn categorize_in_entry() -> bool {
        CATEGORIZE_ENTRY.load(Ordering::Relaxed)
    }

    /// Curseur de texte animé (voir `caret`).
    pub fn smooth_caret() -> bool {
        SMOOTH_CARET.load(Ordering::Relaxed)
    }

    /// Suggestions de tiers pendant la saisie.
    pub fn autocomplete() -> bool {
        AUTOCOMPLETE.load(Ordering::Relaxed)
    }

    /// Montants tapés sans virgule lus en centimes.
    pub fn amounts_in_cents() -> bool {
        CENTS.load(Ordering::Relaxed)
    }

    /// Dossier d'export choisi, sinon celui du fichier de comptes.
    pub fn export_dir(fallback: &std::path::Path) -> PathBuf {
        STATE
            .lock()
            .ok()
            .and_then(|s| s.0.clone())
            .unwrap_or_else(|| fallback.to_path_buf())
    }

    pub fn date(date: bp_core::model::Date) -> String {
        STATE.lock().map(|s| s.1).unwrap_or_default().format(date)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caret_animation_is_off_even_for_old_settings() {
        assert!(!Settings::default().animated_caret);
        let old: Settings = serde_json::from_str(r#"{"smooth_caret": true}"#).unwrap();
        assert!(
            !old.animated_caret,
            "l'ancien réglage activé par défaut est ignoré"
        );
        let chosen: Settings = serde_json::from_str(r#"{"animated_caret": true}"#).unwrap();
        assert!(chosen.animated_caret);
    }

    #[test]
    fn last_account_per_file() {
        let mut s = Settings::default();
        assert_eq!(s.last_account("{F}"), None);
        s.set_last_account("{F}".into(), "a".into());
        s.set_last_account("{G}".into(), "x".into());
        s.set_last_account("{F}".into(), "b".into());
        assert_eq!(s.last_account("{F}"), Some("b"));
        assert_eq!(s.last_accounts.len(), 2);
        for i in 0..150 {
            s.set_last_account(format!("{i}"), "a".into());
        }
        assert_eq!(s.last_accounts.len(), 100);
        let json = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.last_account("149"), Some("a"));
    }

    #[test]
    fn window_geometry_and_hidden_columns_read_back() {
        let old: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(old.saved_window_size(), None);
        assert_eq!(old.hidden_columns, Default::default());
        let s = Settings {
            window_size: Some([1200.0, 760.0]),
            window_pos: Some([-32000.0, -32000.0]),
            hidden_columns: crate::grid::HiddenColumns {
                mode: true,
                ..Default::default()
            },
            ..Default::default()
        };
        let back: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back.saved_window_size(), Some(egui::vec2(1200.0, 760.0)));
        // Fenêtre réduite sous Windows : position ignorée.
        assert_eq!(back.saved_window_pos(), None);
        assert!(back.hidden_columns.mode && !back.hidden_columns.payee);
    }

    #[test]
    fn grid_columns_survive_a_restart() {
        let old: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(old.grid_columns, Default::default(), "anciens réglages");
        let json = r#"{"grid_columns": {"wide": {"date": 150.0, "mode": 90.0,
            "payee_share": 0.6, "amount": 120.0, "balance": 140.0}}}"#;
        let saved: Settings = serde_json::from_str(json).unwrap();
        let again: Settings = serde_json::from_slice(&serde_json::to_vec(&saved).unwrap()).unwrap();
        assert_eq!(again.grid_columns, saved.grid_columns);
        assert!(saved.grid_columns.wide.is_some() && saved.grid_columns.narrow.is_none());
    }
}
