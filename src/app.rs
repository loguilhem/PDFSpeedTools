//! Interface graphique minimaliste, contrastée et bilingue (`eframe` / `egui`).

use std::path::PathBuf;

use eframe::egui;
use zeroize::Zeroize;

use crate::i18n::Language;
use crate::pdf::{self, PdfError};

/// Palette sémantique haute lisibilité pour les éléments personnalisés (cartes, bannières, CTA).
struct Palette {
    card_fill: egui::Color32,
    card_stroke: egui::Color32,
    text_primary: egui::Color32,
    text_secondary: egui::Color32,
    text_muted: egui::Color32,
    accent: egui::Color32,
    accent_disabled_fill: egui::Color32,
    accent_disabled_text: egui::Color32,
    error_fill: egui::Color32,
    error_stroke: egui::Color32,
    error_text: egui::Color32,
    success_fill: egui::Color32,
    success_stroke: egui::Color32,
    success_text: egui::Color32,
}

impl Palette {
    fn for_theme(dark_mode: bool) -> Self {
        if dark_mode {
            Self {
                card_fill: egui::Color32::from_rgb(26, 35, 49),
                card_stroke: egui::Color32::from_rgb(56, 71, 92),
                text_primary: egui::Color32::from_rgb(248, 250, 252),
                text_secondary: egui::Color32::from_rgb(203, 213, 225),
                text_muted: egui::Color32::from_rgb(148, 163, 184),
                accent: egui::Color32::from_rgb(220, 38, 38),
                accent_disabled_fill: egui::Color32::from_rgb(45, 55, 72),
                accent_disabled_text: egui::Color32::from_rgb(148, 163, 184),
                error_fill: egui::Color32::from_rgb(69, 22, 27),
                error_stroke: egui::Color32::from_rgb(220, 76, 76),
                error_text: egui::Color32::from_rgb(254, 215, 215),
                success_fill: egui::Color32::from_rgb(18, 56, 36),
                success_stroke: egui::Color32::from_rgb(52, 180, 108),
                success_text: egui::Color32::from_rgb(209, 250, 229),
            }
        } else {
            Self {
                card_fill: egui::Color32::WHITE,
                card_stroke: egui::Color32::from_rgb(191, 203, 217),
                text_primary: egui::Color32::from_rgb(15, 23, 42),
                text_secondary: egui::Color32::from_rgb(51, 65, 85),
                text_muted: egui::Color32::from_rgb(100, 116, 139),
                accent: egui::Color32::from_rgb(200, 30, 30),
                accent_disabled_fill: egui::Color32::from_rgb(203, 213, 225),
                accent_disabled_text: egui::Color32::from_rgb(100, 116, 139),
                error_fill: egui::Color32::from_rgb(254, 242, 242),
                error_stroke: egui::Color32::from_rgb(208, 60, 60),
                error_text: egui::Color32::from_rgb(138, 22, 22),
                success_fill: egui::Color32::from_rgb(236, 253, 245),
                success_stroke: egui::Color32::from_rgb(34, 150, 88),
                success_text: egui::Color32::from_rgb(15, 92, 48),
            }
        }
    }
}

/// Retour visuel discret affiché sous les contrôles principaux.
enum Status {
    Idle,
    Error(PdfError),
    Cancelled,
    Success(PathBuf),
}

/// État principal de la fenêtre de déverrouillage PDF.
pub struct PdfUnlockApp {
    language: Language,
    dark_mode: bool,
    show_about: bool,
    selected_file: Option<PathBuf>,
    password: String,
    show_password: bool,
    status: Status,
}

impl Drop for PdfUnlockApp {
    fn drop(&mut self) {
        // Efface le mot de passe de la mémoire à la fermeture de l'application.
        self.password.zeroize();
    }
}

impl PdfUnlockApp {
    /// Initialise l'application avec la langue et le thème du système, et installe nos thèmes haute lisibilité.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let dark_mode = cc
            .egui_ctx
            .system_theme()
            .map(|theme| theme == egui::Theme::Dark)
            .unwrap_or(true);

        configure_styles(&cc.egui_ctx);
        apply_theme(&cc.egui_ctx, dark_mode);

        Self {
            language: Language::detect_os(),
            dark_mode,
            show_about: false,
            selected_file: None,
            password: String::new(),
            show_password: false,
            status: Status::Idle,
        }
    }

    /// Réinitialise complètement le formulaire pour traiter un nouveau fichier.
    fn reset(&mut self) {
        self.selected_file = None;
        self.password.zeroize();
        self.show_password = false;
        self.status = Status::Idle;
    }

    /// Ouvre le sélecteur de fichiers natif filtré sur `.pdf`.
    fn pick_pdf_file(&mut self) {
        let mut dialog = rfd::FileDialog::new()
            .set_title(self.language.open_dialog_title())
            .add_filter(self.language.pdf_filter_label(), &["pdf"]);

        if let Some(current) = &self.selected_file
            && let Some(dir) = pdf::suggested_output_dir(current)
        {
            dialog = dialog.set_directory(dir);
        }

        if let Some(path) = dialog.pick_file() {
            self.selected_file = Some(path);
            self.password.zeroize();
            self.show_password = false;
            self.status = Status::Idle;
        }
    }

    /// Déchiffre le PDF sélectionné puis ouvre la boîte de dialogue « Enregistrer sous... ».
    fn unlock_and_save(&mut self) {
        let Some(source_path) = self.selected_file.clone() else {
            return;
        };

        let mut unlocked = match pdf::unlock_pdf(&source_path, &self.password) {
            Ok(doc) => doc,
            Err(err) => {
                self.status = Status::Error(err);
                return;
            }
        };

        let suggested_name = pdf::suggested_output_name(&source_path);
        let mut save_dialog = rfd::FileDialog::new()
            .set_title(self.language.save_dialog_title())
            .add_filter(self.language.pdf_filter_label(), &["pdf"])
            .set_file_name(&suggested_name);

        if let Some(parent_dir) = pdf::suggested_output_dir(&source_path) {
            save_dialog = save_dialog.set_directory(parent_dir);
        }

        let Some(mut destination) = save_dialog.save_file() else {
            self.status = Status::Cancelled;
            return;
        };

        // Ajoute automatiquement l'extension `.pdf` si l'utilisateur l'a omise.
        if destination.extension().is_none() {
            destination.set_extension("pdf");
        }

        match unlocked.save_to_path(&destination) {
            Ok(()) => {
                self.password.zeroize();
                self.show_password = false;
                self.status = Status::Success(destination);
            }
            Err(err) => {
                self.status = Status::Error(err);
            }
        }
    }

    /// Affiche la fenêtre modale « À propos » / « About ».
    fn render_about_window(&mut self, ctx: &egui::Context, palette: &Palette) {
        if !self.show_about {
            return;
        }

        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.show_about = false;
            return;
        }

        let lang = self.language;
        let mut open = self.show_about;
        let mut close_clicked = false;

        egui::Window::new(lang.about_window_title())
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .fixed_size(egui::vec2(430.0, 260.0))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(10.0, 8.0);

                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("PDF Speed Tools")
                            .size(18.0)
                            .strong()
                            .color(palette.text_primary),
                    );
                    ui.label(
                        egui::RichText::new(format!("v{}", env!("CARGO_PKG_VERSION")))
                            .monospace()
                            .color(palette.accent),
                    );
                });

                ui.label(
                    egui::RichText::new(lang.about_description()).color(palette.text_secondary),
                );

                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);

                let authors = env!("CARGO_PKG_AUTHORS");
                let license = env!("CARGO_PKG_LICENSE");

                egui::Grid::new("about_metadata_grid")
                    .num_columns(2)
                    .spacing([12.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(lang.about_author_label())
                                .strong()
                                .color(palette.text_primary),
                        );
                        ui.label(egui::RichText::new(authors).color(palette.text_secondary));
                        ui.end_row();

                        ui.label(
                            egui::RichText::new(lang.about_license_label())
                                .strong()
                                .color(palette.text_primary),
                        );
                        ui.label(
                            egui::RichText::new(format!("{license} — {}", lang.about_license_note()))
                                .color(palette.text_secondary),
                        );
                        ui.end_row();

                        ui.label(
                            egui::RichText::new(lang.about_ciphers_label())
                                .strong()
                                .color(palette.text_primary),
                        );
                        ui.label(
                            egui::RichText::new("RC4-40/128, AES-128, AES-256 (R5/R6)")
                                .color(palette.text_secondary),
                        );
                        ui.end_row();

                        ui.label(
                            egui::RichText::new(lang.about_privacy_label())
                                .strong()
                                .color(palette.text_primary),
                        );
                        ui.label(
                            egui::RichText::new(lang.about_privacy_value())
                                .color(palette.text_secondary),
                        );
                        ui.end_row();
                    });

                ui.add_space(10.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(lang.close_button()).strong(),
                            )
                            .min_size(egui::vec2(96.0, 30.0)),
                        )
                        .clicked()
                    {
                        close_clicked = true;
                    }
                });
            });

        self.show_about = open && !close_clicked;
    }
}

impl eframe::App for PdfUnlockApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let palette = Palette::for_theme(self.dark_mode);
        let lang = self.language;

        let panel_frame = egui::Frame::central_panel(ui.style())
            .inner_margin(egui::Margin::symmetric(22, 18));

        egui::CentralPanel::default()
            .frame(panel_frame)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(10.0, 12.0);

                // Barre supérieure : titre + contrôles (FR/EN, Dark/Light, À propos)
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(lang.app_heading())
                            .size(22.0)
                            .strong()
                            .color(palette.text_primary),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;

                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(lang.about_button_label()).size(12.5),
                                )
                                .min_size(egui::vec2(0.0, 26.0)),
                            )
                            .clicked()
                        {
                            self.show_about = !self.show_about;
                        }

                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(lang.theme_button_label(self.dark_mode))
                                        .size(12.5),
                                )
                                .min_size(egui::vec2(0.0, 26.0)),
                            )
                            .clicked()
                        {
                            self.dark_mode = !self.dark_mode;
                            apply_theme(ui.ctx(), self.dark_mode);
                        }

                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(lang.toggle_button_label())
                                        .size(12.5)
                                        .strong(),
                                )
                                .min_size(egui::vec2(38.0, 26.0)),
                            )
                            .on_hover_text(lang.toggle_button_tooltip())
                            .clicked()
                        {
                            self.language = self.language.toggle();
                        }
                    });
                });

                ui.label(
                    egui::RichText::new(lang.app_subtitle())
                        .size(13.0)
                        .color(palette.text_secondary),
                );

                // Carte principale regroupant les 2 étapes
                let card_frame = egui::Frame::new()
                    .fill(palette.card_fill)
                    .stroke(egui::Stroke::new(1.0, palette.card_stroke))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(16, 14));

                let mut submit_via_enter = false;
                let has_file = self.selected_file.is_some();

                card_frame.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);

                    // 1. Sélection du fichier PDF
                    ui.label(
                        egui::RichText::new(lang.step_file_title())
                            .strong()
                            .color(palette.text_primary),
                    );

                    ui.horizontal(|ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(lang.select_pdf_button()).strong(),
                                )
                                .min_size(egui::vec2(165.0, 32.0)),
                            )
                            .clicked()
                        {
                            self.pick_pdf_file();
                        }

                        match &self.selected_file {
                            Some(path) => {
                                let file_name = path
                                    .file_name()
                                    .and_then(|name| name.to_str())
                                    .unwrap_or(lang.selected_file_fallback());
                                ui.label(
                                    egui::RichText::new(file_name)
                                        .strong()
                                        .color(palette.text_primary),
                                )
                                .on_hover_text(path.display().to_string());
                            }
                            None => {
                                ui.label(
                                    egui::RichText::new(lang.no_file_selected())
                                        .color(palette.text_muted),
                                );
                            }
                        }
                    });

                    ui.add_space(2.0);
                    ui.separator();
                    ui.add_space(2.0);

                    // 2. Champ de saisie du mot de passe (masqué + option afficher/masquer)
                    ui.label(
                        egui::RichText::new(lang.step_password_title())
                            .strong()
                            .color(if has_file {
                                palette.text_primary
                            } else {
                                palette.text_muted
                            }),
                    );

                    ui.horizontal(|ui| {
                        let toggle_width = 86.0;
                        let input_width = (ui.available_width() - toggle_width - 10.0).max(160.0);

                        let response = ui.add_enabled(
                            has_file,
                            egui::TextEdit::singleline(&mut self.password)
                                .password(!self.show_password)
                                .hint_text(lang.password_hint())
                                .margin(egui::Margin::symmetric(10, 7))
                                .desired_width(input_width),
                        );

                        if has_file
                            && response.lost_focus()
                            && ui.input(|input| input.key_pressed(egui::Key::Enter))
                        {
                            submit_via_enter = true;
                        }

                        let toggle_label = if self.show_password {
                            lang.hide_password()
                        } else {
                            lang.show_password()
                        };
                        if ui
                            .add_enabled(
                                has_file,
                                egui::Button::new(toggle_label)
                                    .min_size(egui::vec2(toggle_width, 32.0)),
                            )
                            .clicked()
                        {
                            self.show_password = !self.show_password;
                        }
                    });
                });

                // 3. Bouton d'action principal « Déverrouiller » haute visibilité
                let cta_fill = if has_file {
                    palette.accent
                } else {
                    palette.accent_disabled_fill
                };
                let cta_text_color = if has_file {
                    egui::Color32::WHITE
                } else {
                    palette.accent_disabled_text
                };

                let unlock_clicked = ui
                    .add_enabled(
                        has_file,
                        egui::Button::new(
                            egui::RichText::new(lang.unlock_button())
                                .size(15.0)
                                .strong()
                                .color(cta_text_color),
                        )
                        .fill(cta_fill)
                        .stroke(egui::Stroke::NONE)
                        .corner_radius(egui::CornerRadius::same(7))
                        .min_size(egui::vec2(ui.available_width(), 40.0)),
                    )
                    .clicked();

                if unlock_clicked || submit_via_enter {
                    self.unlock_and_save();
                }

                // 4. Retour visuel (erreur, annulation ou succès)
                let mut reset_requested = false;
                match &self.status {
                    Status::Idle => {}
                    Status::Cancelled => {
                        ui.label(
                            egui::RichText::new(lang.save_cancelled())
                                .size(13.0)
                                .color(palette.text_secondary),
                        );
                    }
                    Status::Error(err) => {
                        let message = lang.format_pdf_error(err);
                        egui::Frame::new()
                            .fill(palette.error_fill)
                            .stroke(egui::Stroke::new(1.2, palette.error_stroke))
                            .corner_radius(egui::CornerRadius::same(7))
                            .inner_margin(egui::Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    egui::RichText::new(message)
                                        .strong()
                                        .color(palette.error_text),
                                );
                            });
                    }
                    Status::Success(saved_path) => {
                        egui::Frame::new()
                            .fill(palette.success_fill)
                            .stroke(egui::Stroke::new(1.2, palette.success_stroke))
                            .corner_radius(egui::CornerRadius::same(7))
                            .inner_margin(egui::Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    egui::RichText::new(lang.success_title())
                                        .strong()
                                        .color(palette.success_text),
                                );
                                ui.label(
                                    egui::RichText::new(saved_path.display().to_string())
                                        .monospace()
                                        .size(12.5)
                                        .color(palette.success_text),
                                );
                                ui.add_space(6.0);
                                if ui
                                    .add(
                                        egui::Button::new(lang.reset_button())
                                            .min_size(egui::vec2(0.0, 28.0)),
                                    )
                                    .clicked()
                                {
                                    reset_requested = true;
                                }
                            });
                    }
                }

                if reset_requested {
                    self.reset();
                }
            });

        self.render_about_window(ui.ctx(), &palette);
    }
}

/// Configure la typographie et les thèmes haute lisibilité (clair & sombre).
fn configure_styles(ctx: &egui::Context) {
    ctx.set_visuals_of(egui::Theme::Dark, build_dark_visuals());
    ctx.set_visuals_of(egui::Theme::Light, build_light_visuals());

    ctx.all_styles_mut(|style| {
        style.text_styles.insert(
            egui::TextStyle::Heading,
            egui::FontId::proportional(22.0),
        );
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(14.5));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
        style
            .text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(12.5));
        style
            .text_styles
            .insert(egui::TextStyle::Monospace, egui::FontId::monospace(13.0));
        style.spacing.button_padding = egui::vec2(12.0, 6.0);
    });
}

/// Applique le thème actif (sombre ou clair) sur le contexte `egui`.
fn apply_theme(ctx: &egui::Context, dark_mode: bool) {
    let theme = if dark_mode {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    ctx.set_theme(theme);
}

/// Thème sombre haute lisibilité (ardoise profonde + texte quasi blanc + bordures nettes).
fn build_dark_visuals() -> egui::Visuals {
    let mut v = egui::Visuals::dark();
    v.panel_fill = egui::Color32::from_rgb(15, 22, 32);
    v.window_fill = egui::Color32::from_rgb(24, 33, 47);
    v.faint_bg_color = egui::Color32::from_rgb(26, 35, 49);
    v.extreme_bg_color = egui::Color32::from_rgb(11, 16, 24);
    v.override_text_color = Some(egui::Color32::from_rgb(241, 245, 249));
    v.window_corner_radius = egui::CornerRadius::same(10);
    v.window_stroke = egui::Stroke::new(1.2, egui::Color32::from_rgb(71, 85, 105));

    v.selection.bg_fill = egui::Color32::from_rgb(185, 28, 28);
    v.selection.stroke = egui::Stroke::new(1.5, egui::Color32::from_rgb(248, 113, 113));

    v.widgets.noninteractive.bg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(56, 71, 92));
    v.widgets.noninteractive.fg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(226, 232, 240));

    v.widgets.inactive.bg_fill = egui::Color32::from_rgb(38, 50, 68);
    v.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(38, 50, 68);
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(82, 99, 122));
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(248, 250, 252));
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(6);

    v.widgets.hovered.bg_fill = egui::Color32::from_rgb(51, 65, 85);
    v.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(51, 65, 85);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.2, egui::Color32::from_rgb(148, 163, 184));
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(6);

    v.widgets.active.bg_fill = egui::Color32::from_rgb(64, 80, 104);
    v.widgets.active.weak_bg_fill = egui::Color32::from_rgb(64, 80, 104);
    v.widgets.active.bg_stroke = egui::Stroke::new(1.5, egui::Color32::from_rgb(248, 113, 113));
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
    v.widgets.active.corner_radius = egui::CornerRadius::same(6);

    v
}

/// Thème clair haute lisibilité (papier clair + cartes blanches + texte encre très contrasté).
fn build_light_visuals() -> egui::Visuals {
    let mut v = egui::Visuals::light();
    v.panel_fill = egui::Color32::from_rgb(238, 242, 247);
    v.window_fill = egui::Color32::WHITE;
    v.faint_bg_color = egui::Color32::from_rgb(248, 250, 252);
    v.extreme_bg_color = egui::Color32::WHITE;
    v.override_text_color = Some(egui::Color32::from_rgb(15, 23, 42));
    v.window_corner_radius = egui::CornerRadius::same(10);
    v.window_stroke = egui::Stroke::new(1.2, egui::Color32::from_rgb(148, 163, 184));

    v.selection.bg_fill = egui::Color32::from_rgb(200, 30, 30);
    v.selection.stroke = egui::Stroke::new(1.5, egui::Color32::from_rgb(200, 30, 30));

    v.widgets.noninteractive.bg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(191, 203, 217));
    v.widgets.noninteractive.fg_stroke =
        egui::Stroke::new(1.0, egui::Color32::from_rgb(30, 41, 59));

    v.widgets.inactive.bg_fill = egui::Color32::from_rgb(226, 232, 240);
    v.widgets.inactive.weak_bg_fill = egui::Color32::from_rgb(226, 232, 240);
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(130, 147, 168));
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(15, 23, 42));
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(6);

    v.widgets.hovered.bg_fill = egui::Color32::from_rgb(203, 213, 225);
    v.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(203, 213, 225);
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.2, egui::Color32::from_rgb(71, 85, 105));
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(15, 23, 42));
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(6);

    v.widgets.active.bg_fill = egui::Color32::from_rgb(186, 198, 214);
    v.widgets.active.weak_bg_fill = egui::Color32::from_rgb(186, 198, 214);
    v.widgets.active.bg_stroke = egui::Stroke::new(1.5, egui::Color32::from_rgb(200, 30, 30));
    v.widgets.active.fg_stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(15, 23, 42));
    v.widgets.active.corner_radius = egui::CornerRadius::same(6);

    v
}
