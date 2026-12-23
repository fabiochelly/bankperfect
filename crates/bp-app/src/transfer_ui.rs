//! Transferts de compte à compte (Ctrl+Maj+T), conversion d'une ligne en
//! transfert et ventilation d'une opération (F6).

use bp_core::edit::mode_for_amount;
use bp_core::model::{Amount, Date, Operation};
use bp_core::split::{self, SplitPart, TransferKind, TransferRequest};
use bp_core::{tr, tr_mark};
use egui::{Key, RichText, vec2};
use egui_phosphor::regular as icon;
use serde::{Deserialize, Serialize};

use crate::document::OpenDoc;
use crate::format::money;
use crate::theme::{Palette, palette};
use crate::tools::Outcome;
use crate::ui_kit;

/// Derniers paramètres d'un transfert, gardés dans le fichier.
const LAST_KEY: &str = "transfer.v6";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct LastTransfer {
    kind: usize,
    category: Option<u32>,
    details: String,
    from: String,
    to: String,
}

fn account_index(doc: &OpenDoc, uid: &str) -> Option<usize> {
    doc.document
        .accounts
        .iter()
        .position(|a| a.uid == uid && !a.disabled)
}

/// Liste déroulante des comptes actifs.
fn account_combo(
    ui: &mut egui::Ui,
    id: &str,
    doc: &OpenDoc,
    value: &mut usize,
    width: f32,
    except: Option<usize>,
) {
    let name = doc
        .document
        .accounts
        .get(*value)
        .map(|a| a.name.clone())
        .unwrap_or_default();
    crate::ui_kit::Combo::new(id)
        .selected_text(name)
        .width(width)
        .show_ui(ui, |ui| {
            for &i in &doc.document.account_order {
                let account = &doc.document.accounts[i];
                if account.disabled || Some(i) == except {
                    continue;
                }
                ui.selectable_value(value, i, format!("{}  {}", icon::BANK, account.name));
            }
        });
}

// ─────────────────────────── Transfert ───────────────────────────

pub struct TransferForm {
    date: String,
    kind: TransferKind,
    from: usize,
    to: usize,
    amount: String,
    details: String,
    category: Option<u32>,
    error: Option<String>,
}

impl TransferForm {
    pub fn new(doc: &OpenDoc) -> Self {
        let last: LastTransfer = bp_core::feature_store::get(&doc.document, LAST_KEY)
            .and_then(Result::ok)
            .unwrap_or_default();
        let from = account_index(doc, &last.from).unwrap_or(doc.account);
        let to = account_index(doc, &last.to)
            .filter(|&t| t != from)
            .or_else(|| {
                doc.document
                    .account_order
                    .iter()
                    .copied()
                    .find(|&i| i != from && !doc.document.accounts[i].disabled)
            })
            .unwrap_or(from);
        Self {
            date: Date::today().to_string(),
            kind: TransferKind::ALL
                .get(last.kind)
                .copied()
                .unwrap_or(TransferKind::Transfer),
            from,
            to,
            amount: String::new(),
            details: last.details,
            category: last.category,
            error: None,
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, doc: &mut OpenDoc) -> Outcome {
        let mut outcome = Outcome::Keep;
        let width = ui_kit::dialog_width(ctx, 0.5, 640.0, 820.0);
        let mut submit = false;
        crate::dialogs::modal(ctx, "transfer").show(ctx, |ui| {
            ui.set_width(width);
            let pal = palette(ui);
            crate::dialogs::header(ui, icon::ARROWS_LEFT_RIGHT, pal.accent, tr!("Transfert de compte à compte"));
            ui_kit::subtitle(ui, tr!("Deux lignes liées sont créées : une sortie dans le compte débité, une entrée dans le compte crédité."));
            let inner = width - 2.0 * ui_kit::CARD_PADDING - 2.0;
            ui_kit::section(ui, width, icon::BANK, tr!("Comptes"), |ui| {
                let half = (inner - 60.0) / 2.0;
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(tr!("Débité")).color(pal.negative));
                        account_combo(ui, "transfer_from", doc, &mut self.from, half, None);
                    });
                    ui.vertical(|ui| {
                        ui.add_space(20.0);
                        if ui.add_sized(vec2(40.0, 32.0), egui::Button::new(icon::ARROWS_LEFT_RIGHT)).on_hover_text(tr!("Inverser")).clicked() {
                            std::mem::swap(&mut self.from, &mut self.to);
                        }
                    });
                    ui.vertical(|ui| {
                        ui.label(RichText::new(tr!("Crédité")).color(pal.positive));
                        account_combo(ui, "transfer_to", doc, &mut self.to, half, Some(self.from));
                    });
                });
            });
            ui_kit::section(ui, width, crate::format::currency_icon(doc.main_currency()), tr!("Transfert"), |ui| {
                ui.horizontal(|ui| {
                    crate::datepicker::date_field(ui, "transfer_date", &mut self.date, 200.0, crate::datepicker::Placement::Popup);
                    ui.add_space(12.0);
                    let amount = ui.add(crate::theme::field(&mut self.amount).hint_text(tr!("Montant")).desired_width(inner - 200.0 - 12.0 - 8.0));
                    if amount.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        submit = true;
                    }
                    if self.amount.is_empty() && !amount.has_focus() && !amount.lost_focus() && ui.ctx().memory(|m| m.focused().is_none()) {
                        amount.request_focus();
                    }
                });
                ui.add_space(10.0);
                let options: Vec<(TransferKind, &str, &str, egui::Color32)> = TransferKind::ALL
                    .iter()
                    .map(|&k| {
                        let glyph = match k {
                            TransferKind::Transfer => icon::ARROWS_LEFT_RIGHT,
                            TransferKind::Cheque => icon::NOTE_PENCIL,
                            TransferKind::Cash => icon::MONEY,
                        };
                        (k, glyph, k.label(), pal.accent)
                    })
                    .collect();
                ui_kit::segmented(ui, &mut self.kind, &options, 34.0, Some(inner));
                ui.add_space(4.0);
                let (out_mode, in_mode) = self.kind.modes();
                ui.label(
                    RichText::new(tr!(
                        "Modes : « {} » dans le compte débité, « {} » dans le compte crédité",
                        bp_core::model::Mode::Standard(out_mode).label(),
                        bp_core::model::Mode::Standard(in_mode).label()
                    ))
                    .size(12.5)
                    .color(pal.muted),
                );
            });
            ui_kit::section(ui, width, icon::TAG, tr!("Détail et catégorie"), |ui| {
                ui.add(crate::theme::field(&mut self.details).hint_text(tr!("Détail (facultatif)")).desired_width(inner));
                ui.add_space(8.0);
                ui_kit::category_combo(ui, "transfer_category", &doc.document, &doc.category_styles, &mut self.category, inner);
            });
            if let Some(error) = &self.error {
                ui.label(RichText::new(format!("{}  {error}", icon::WARNING)).color(pal.negative));
            }
            crate::dialogs::footer(ui, |ui| {
                if crate::dialogs::primary(ui, &format!("{}  {}", icon::CHECK, tr!("Créer le transfert")), true).clicked() {
                    submit = true;
                }
                if crate::dialogs::button(ui, tr!("Annuler")).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    outcome = Outcome::Close;
                }
            });
        });
        if submit {
            outcome = self.submit(doc).unwrap_or_else(|e| {
                self.error = Some(e);
                Outcome::Keep
            });
        }
        outcome
    }

    fn submit(&mut self, doc: &mut OpenDoc) -> Result<Outcome, String> {
        let date = Date::parse_fr(&self.date, Date::today()).ok_or(tr!("Date invalide"))?;
        let amount = Amount::parse(&self.amount)
            .filter(|a| a.0 != 0)
            .ok_or(tr!("Montant invalide"))?;
        let request = TransferRequest {
            date,
            kind: self.kind,
            details: self.details.trim().to_string(),
            category: self.category,
            amount: amount.abs(),
            from: self.from,
            to: self.to,
        };
        let lines = doc
            .edit_accounts(tr_mark!("transfert"), &[self.from, self.to], |d| {
                split::create_transfer(d, &request)
            })
            .map_err(|e| capitalize(&e.to_string()))?;
        let last = LastTransfer {
            kind: TransferKind::ALL
                .iter()
                .position(|&k| k == self.kind)
                .unwrap_or(0),
            category: self.category,
            details: request.details.clone(),
            from: doc.document.accounts[self.from].uid.clone(),
            to: doc.document.accounts[self.to].uid.clone(),
        };
        let _ = bp_core::feature_store::set(&mut doc.document, LAST_KEY, &last);
        for (account, line) in [lines.first, lines.second] {
            if account == doc.account {
                doc.select_lines(&[line]);
            }
        }
        Ok(Outcome::Done(tr!(
            "Transfert de {} de « {} » vers « {} »",
            money(amount.abs(), &doc.document.accounts[self.from].currency),
            doc.document.accounts[self.from].name,
            doc.document.accounts[self.to].name
        )))
    }
}

// ─────────────────────────── Conversion ───────────────────────────

pub struct ConvertForm {
    line: usize,
    other: usize,
    error: Option<String>,
}

impl ConvertForm {
    pub fn new(doc: &OpenDoc, line: usize) -> Self {
        let other = doc
            .document
            .account_order
            .iter()
            .copied()
            .find(|&i| i != doc.account && !doc.document.accounts[i].disabled)
            .unwrap_or(doc.account);
        Self {
            line,
            other,
            error: None,
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, doc: &mut OpenDoc) -> Outcome {
        let mut outcome = Outcome::Keep;
        let width = ui_kit::dialog_width(ctx, 0.45, 600.0, 760.0);
        let mut submit = false;
        let op = doc.operation(self.line).clone();
        crate::dialogs::modal(ctx, "convert_transfer").show(ctx, |ui| {
            ui.set_width(width);
            let pal = palette(ui);
            crate::dialogs::header(ui, icon::ARROWS_LEFT_RIGHT, pal.accent, tr!("Convertir en transfert"));
            ui_kit::subtitle(ui, tr!("La ligne devient un transfert lié : sa contrepartie est créée dans le compte choisi."));
            let inner = width - 2.0 * ui_kit::CARD_PADDING - 2.0;
            ui_kit::section(ui, width, icon::LIST_BULLETS, tr!("Ligne"), |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(op.date.to_string()).color(pal.fg_dark));
                    ui.add_space(8.0);
                    ui.label(RichText::new(&op.payee).family(crate::theme::medium()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let color = if op.amount.is_negative() { pal.negative } else { pal.positive };
                        ui.label(RichText::new(money(op.amount, &doc.current_account().currency)).color(color));
                    });
                });
            });
            let label = if op.amount.is_negative() { tr!("Compte crédité") } else { tr!("Compte débité") };
            ui_kit::section(ui, width, icon::BANK, label, |ui| {
                account_combo(ui, "convert_other", doc, &mut self.other, inner, Some(doc.account));
                ui.add_space(4.0);
                if let Some(mode) = split::reciprocal_mode(&op.mode) {
                    ui.label(
                        RichText::new(tr!("Mode de la contrepartie : « {} »", bp_core::model::Mode::Standard(mode).label()))
                            .size(12.5)
                            .color(pal.muted),
                    );
                }
            });
            if let Some(error) = &self.error {
                ui.label(RichText::new(format!("{}  {error}", icon::WARNING)).color(pal.negative));
            }
            crate::dialogs::footer(ui, |ui| {
                if crate::dialogs::primary(ui, &format!("{}  {}", icon::CHECK, tr!("Convertir")), true).clicked() {
                    submit = true;
                }
                if crate::dialogs::button(ui, tr!("Annuler")).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    outcome = Outcome::Close;
                }
            });
        });
        if submit {
            let (account, line, other) = (doc.account, self.line, self.other);
            match doc.edit_accounts(
                tr_mark!("conversion en transfert"),
                &[account, other],
                |d| split::convert_to_transfer(d, account, line, other),
            ) {
                Ok(_) => {
                    doc.select_lines(&[line]);
                    outcome = Outcome::Done(tr!(
                        "Ligne liée au compte « {} »",
                        doc.document.accounts[other].name
                    ));
                }
                Err(e) => self.error = Some(capitalize(&e.to_string())),
            }
        }
        outcome
    }
}

// ─────────────────────────── Ventilation ───────────────────────────

struct PartDraft {
    details: String,
    category: Option<u32>,
    /// Montant saisi, dans le sens de l'opération ; précédé d'un moins, la
    /// part va dans l'autre sens (impôt retenu sur un salaire, remise).
    amount: String,
}

impl PartDraft {
    fn empty() -> Self {
        Self {
            details: String::new(),
            category: None,
            amount: String::new(),
        }
    }

    /// Part de sens contraire à l'opération (même si son montant n'est pas
    /// encore saisi : « - » seul).
    fn reversed(&self) -> bool {
        self.amount.trim_start().starts_with('-')
    }

    fn reverse(&mut self) {
        self.amount = match self.amount.trim_start().strip_prefix('-') {
            Some(rest) => rest.to_string(),
            None => format!("-{}", self.amount.trim_start()),
        };
    }
}

pub struct SplitForm {
    line: usize,
    parts: Vec<PartDraft>,
    /// La première part reçoit ce qui reste à ventiler, tant que l'utilisateur
    /// n'a pas saisi son montant lui-même (ni demandé une répartition égale).
    first_absorbs: bool,
    error: Option<String>,
}

impl SplitForm {
    pub fn new(doc: &OpenDoc, line: usize) -> Self {
        // Comme dans l'ancienne version : la première part garde tout le
        // montant, les suivantes sont à saisir et la première diminue d'autant
        // (et non deux moitiés imposées).
        let op = doc.operation(line);
        let parts = vec![
            PartDraft {
                details: op.details.clone(),
                category: op.category,
                amount: money(op.amount.abs(), ""),
            },
            PartDraft::empty(),
        ];
        Self {
            line,
            parts,
            first_absorbs: true,
            error: None,
        }
    }

    /// Première part = montant de l'opération moins les autres parts.
    fn absorb_remainder(&mut self, total: Amount) {
        if !self.first_absorbs {
            return;
        }
        let others: i64 = self.parts[1..]
            .iter()
            .filter_map(|p| Amount::parse(&p.amount))
            .map(|a| a.0)
            .sum();
        let rest = total.0 - others;
        self.parts[0].amount = if rest > 0 {
            money(Amount(rest), "")
        } else {
            String::new()
        };
    }

    fn parsed(&self) -> Vec<Option<Amount>> {
        self.parts
            .iter()
            .map(|p| Amount::parse(&p.amount))
            .collect()
    }

    pub fn show(&mut self, ctx: &egui::Context, doc: &mut OpenDoc) -> Outcome {
        let mut outcome = Outcome::Keep;
        let width = ui_kit::dialog_width(ctx, 0.6, 760.0, 1000.0);
        let mut submit = false;
        let op = doc.operation(self.line).clone();
        let currency = doc.current_account().currency.clone();
        crate::dialogs::modal(ctx, "split").show(ctx, |ui| {
            ui.set_width(width);
            let pal = palette(ui);
            crate::dialogs::header(ui, icon::ARROWS_SPLIT, pal.accent, tr!("Ventiler l'opération"));
            ui_kit::subtitle(ui, tr!("L'opération est remplacée par une ligne par part, chacune avec son détail, sa catégorie et son montant."));
            ui_kit::card(ui, width, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(op.date.to_string()).color(pal.fg_dark));
                    ui.add_space(8.0);
                    ui.label(RichText::new(&op.payee).family(crate::theme::medium()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let color = if op.amount.is_negative() { pal.negative } else { pal.positive };
                        ui.label(RichText::new(money(op.amount, &currency)).size(18.0).family(crate::theme::semibold()).color(color));
                    });
                });
            });
            if doc.sister_of(self.line).is_some() {
                ui.add_space(8.0);
                ui.label(
                    RichText::new(format!(
                        "{}  {}",
                        icon::WARNING,
                        tr!("Cette ligne fait partie d'un transfert : la ventiler rompt le lien avec l'autre compte.")
                    ))
                    .color(pal.warning),
                );
            }
            ui.add_space(12.0);
            self.parts_table(ui, doc, &op, width, &pal);
            self.absorb_remainder(op.amount.abs());
            let amounts = self.parsed();
            let total: Amount = amounts.iter().flatten().copied().sum();
            let remaining = Amount(op.amount.0.abs() - total.0);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(format!("{}  {}", icon::PLUS, tr!("Ajouter une part"))).clicked() {
                    self.parts.push(PartDraft {
                        amount: if remaining.0 > 0 { money(remaining, "") } else { String::new() },
                        ..PartDraft::empty()
                    });
                }
                if ui.button(format!("{}  {}", icon::EQUALS, tr!("Répartir également"))).on_hover_text(tr!("Même montant pour chaque part")).clicked() {
                    let shares = split::split_evenly(op.amount.abs(), self.parts.len());
                    self.first_absorbs = false;
                    for (p, a) in self.parts.iter_mut().zip(shares) {
                        p.amount = money(a, "");
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let missing = amounts.iter().any(|a| !a.is_some_and(|a| a.0 != 0));
                    let (text, color) = match remaining.0.cmp(&0) {
                        std::cmp::Ordering::Equal if missing => (tr!("Saisissez le montant de chaque part").to_string(), pal.warning),
                        std::cmp::Ordering::Equal => (format!("{}  {}", icon::CHECK_CIRCLE, tr!("Tout est ventilé")), pal.positive),
                        std::cmp::Ordering::Greater => (tr!("Reste à ventiler : {}", money(remaining, &currency)), pal.warning),
                        std::cmp::Ordering::Less => (tr!("Dépassement : {}", money(Amount(-remaining.0), &currency)), pal.negative),
                    };
                    ui.label(RichText::new(text).family(crate::theme::medium()).color(color));
                });
            });
            ui.add_space(8.0);
            self.balance_line(ui, &op, &currency, &pal);
            if let Some(error) = &self.error {
                ui.label(RichText::new(format!("{}  {error}", icon::WARNING)).color(pal.negative));
            }
            crate::dialogs::footer(ui, |ui| {
                let ready = remaining.0 == 0 && amounts.iter().all(|a| a.is_some_and(|a| a.0 != 0)) && self.parts.len() >= 2;
                if crate::dialogs::primary(ui, &format!("{}  {}", icon::CHECK, tr!("Ventiler en {} lignes", self.parts.len())), ready).clicked() {
                    submit = true;
                }
                if crate::dialogs::button(ui, tr!("Annuler")).clicked() || ui.input(|i| i.key_pressed(Key::Escape)) {
                    outcome = Outcome::Close;
                }
            });
        });
        if submit {
            let parts: Vec<SplitPart> = self
                .parts
                .iter()
                .zip(self.parsed())
                .map(|(p, a)| SplitPart {
                    details: p.details.trim().to_string(),
                    category: p.category,
                    amount: a.unwrap_or_default(),
                })
                .collect();
            match doc.split_line(self.line, &parts) {
                Ok(lines) => {
                    doc.select_lines(&lines);
                    outcome = Outcome::Done(tr!("Opération ventilée en {} lignes", lines.len()));
                }
                Err(e) => self.error = Some(capitalize(&e.to_string())),
            }
        }
        outcome
    }

    /// Sous le tableau : comment saisir une part de sens contraire, puis, dès
    /// qu'il y en a une, le bilan recettes / dépenses / net.
    fn balance_line(&self, ui: &mut egui::Ui, op: &Operation, currency: &str, pal: &Palette) {
        if !self.parts.iter().any(PartDraft::reversed) {
            let hint = if op.amount.is_negative() {
                tr!(
                    "Une remise ou un remboursement compris dans le montant ? Saisissez-le avec un signe moins."
                )
            } else {
                tr!(
                    "Un impôt ou des frais retenus sur le montant ? Saisissez-les avec un signe moins."
                )
            };
            ui.label(RichText::new(format!("{}  {hint}", icon::INFO)).color(pal.muted));
            return;
        }
        let sign = if op.amount.is_negative() { -1 } else { 1 };
        let amounts: Vec<i64> = self
            .parsed()
            .into_iter()
            .flatten()
            .map(|a| sign * a.0)
            .collect();
        let income: i64 = amounts.iter().filter(|a| **a > 0).sum();
        let expense: i64 = amounts.iter().filter(|a| **a < 0).sum();
        ui.horizontal(|ui| {
            for (label, value, color) in [
                (tr!("Recettes"), income, pal.positive),
                (tr!("Dépenses"), expense, pal.negative),
                (tr!("Net"), income + expense, pal.fg),
            ] {
                ui.label(RichText::new(label).color(pal.muted));
                ui.label(
                    RichText::new(money(Amount(value), currency))
                        .family(crate::theme::medium())
                        .color(color),
                );
                ui.add_space(14.0);
            }
        });
    }

    fn parts_table(
        &mut self,
        ui: &mut egui::Ui,
        doc: &OpenDoc,
        op: &Operation,
        width: f32,
        pal: &Palette,
    ) {
        let amount_w = 130.0;
        let sense_w = 104.0;
        let buttons_w = 60.0;
        let gap = 10.0;
        let rest = width - amount_w - sense_w - buttons_w - 40.0 - 5.0 * gap;
        let sum: i64 = self.parsed().into_iter().flatten().map(|a| a.0).sum();
        let remaining = op.amount.0.abs() - sum;
        let details_w = rest * 0.5;
        let category_w = rest - details_w;
        let mut remove = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            ui_kit::cell(
                ui,
                30.0,
                egui::Align::Max,
                RichText::new(tr!("N°")).color(pal.fg_dark),
            );
            ui_kit::cell(
                ui,
                details_w,
                egui::Align::Min,
                RichText::new(tr!("Détail"))
                    .family(crate::theme::semibold())
                    .color(pal.fg_dark),
            );
            ui_kit::cell(
                ui,
                category_w,
                egui::Align::Min,
                RichText::new(tr!("Catégorie"))
                    .family(crate::theme::semibold())
                    .color(pal.fg_dark),
            );
            ui_kit::cell(
                ui,
                sense_w,
                egui::Align::Min,
                RichText::new(tr!("Sens"))
                    .family(crate::theme::semibold())
                    .color(pal.fg_dark),
            );
            ui_kit::cell(
                ui,
                amount_w,
                egui::Align::Max,
                RichText::new(tr!("Montant"))
                    .family(crate::theme::semibold())
                    .color(pal.fg_dark),
            );
        });
        egui::ScrollArea::vertical()
            .id_salt("split_parts")
            .max_height(ui_kit::dialog_height(ui.ctx(), 0.45))
            .show(ui, |ui| {
                let can_remove = self.parts.len() > 2;
                let mut first_typed = false;
                for (k, part) in self.parts.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = gap;
                        ui.set_min_height(36.0);
                        ui_kit::cell(
                            ui,
                            30.0,
                            egui::Align::Max,
                            RichText::new(format!("{}", k + 1)).color(pal.muted),
                        );
                        ui.add(
                            crate::theme::field(&mut part.details)
                                .hint_text(tr!("Détail"))
                                .desired_width(details_w),
                        );
                        ui_kit::category_combo_fixed(
                            ui,
                            &format!("split_cat_{k}"),
                            &doc.document,
                            &doc.category_styles,
                            &mut part.category,
                            category_w,
                        );
                        if sense_button(ui, doc, op, part.reversed(), sense_w, pal) {
                            part.reverse();
                            first_typed |= k == 0;
                        }
                        let amount = ui.add(
                            crate::theme::field(&mut part.amount)
                                .horizontal_align(egui::Align::Max)
                                .hint_text(tr!("0,00"))
                                .desired_width(amount_w),
                        );
                        if k == 0 && amount.changed() {
                            first_typed = true;
                        }
                        // Ce que devrait valoir cette part pour tomber juste.
                        let wanted =
                            Amount(Amount::parse(&part.amount).unwrap_or_default().0 + remaining);
                        let fill = egui::Button::new(RichText::new(icon::EQUALS).color(pal.muted))
                            .frame(false);
                        if ui
                            .add_enabled(remaining != 0 && wanted.0 != 0, fill)
                            .on_hover_text(tr!("Mettre le reste ici : {}", money(wanted, "")))
                            .clicked()
                        {
                            part.amount = money(wanted, "");
                            first_typed |= k == 0;
                        }
                        if can_remove
                            && ui
                                .add(
                                    egui::Button::new(RichText::new(icon::TRASH).color(pal.muted))
                                        .frame(false),
                                )
                                .on_hover_text(tr!("Retirer cette part"))
                                .clicked()
                        {
                            remove = Some(k);
                        }
                    });
                    ui.add_space(6.0);
                }
                if first_typed {
                    self.first_absorbs = false;
                }
            });
        if let Some(k) = remove {
            self.parts.remove(k);
        }
    }
}

/// Pastille « Recette » ou « Dépense » d'une part ; un clic inverse son sens.
/// L'infobulle annonce le mode de paiement s'il doit changer avec le sens.
fn sense_button(
    ui: &mut egui::Ui,
    doc: &OpenDoc,
    op: &Operation,
    reversed: bool,
    width: f32,
    pal: &Palette,
) -> bool {
    let expense = op.amount.is_negative() != reversed;
    let (glyph, label, color) = if expense {
        (icon::ARROW_DOWN_RIGHT, tr!("Dépense"), pal.negative)
    } else {
        (icon::ARROW_UP_RIGHT, tr!("Recette"), pal.positive)
    };
    let mut tip = tr!("Cliquez pour changer le sens de cette part").to_string();
    let mode = mode_for_amount(
        &doc.document,
        &op.mode,
        Amount(if expense { -1 } else { 1 }),
    );
    if mode != op.mode {
        tip = format!("{tip}\n{}", tr!("Mode de paiement : {}", mode.label()));
    }
    let button = egui::Button::new(RichText::new(format!("{glyph}  {label}")).color(color))
        .fill(color.gamma_multiply(0.12))
        .min_size(vec2(width, 30.0));
    ui.add(button)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tip)
        .clicked()
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| {
        c.to_uppercase().collect::<String>() + chars.as_str()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(amounts: &[&str]) -> SplitForm {
        SplitForm {
            line: 0,
            parts: amounts
                .iter()
                .map(|a| PartDraft {
                    amount: (*a).into(),
                    ..PartDraft::empty()
                })
                .collect(),
            first_absorbs: true,
            error: None,
        }
    }

    /// Salaire net de 2 000 € : saisir l'impôt retenu suffit, la première
    /// part devient le brut.
    #[test]
    fn negative_part_raises_the_first() {
        let total = Amount::from_cents(200_000);
        let mut f = form(&["", "-500"]);
        f.absorb_remainder(total);
        assert_eq!(
            f.parsed(),
            [
                Some(Amount::from_cents(250_000)),
                Some(Amount::from_cents(-50_000))
            ]
        );
        // Une part trop élevée (faute de frappe) ne crée pas d'elle-même une
        // part de sens contraire.
        let mut f = form(&["", "2500"]);
        f.absorb_remainder(total);
        assert_eq!(f.parts[0].amount, "");
    }

    #[test]
    fn sense_toggles_before_and_after_typing() {
        let mut part = PartDraft::empty();
        part.reverse();
        assert!(part.reversed());
        part.amount.push_str("12,50");
        assert_eq!(Amount::parse(&part.amount), Some(Amount::from_cents(-1250)));
        part.reverse();
        assert_eq!(part.amount, "12,50");
    }
}
