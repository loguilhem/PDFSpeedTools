//! Interface graphique minimaliste `eframe` / `egui`.

use std::path::PathBuf;

use eframe::egui;
use zeroize::Zeroize;

use crate::pdf;

/// Retour visuel discret affiché sous les contrôles principaux.
enum Status {
    Idle,
    Error(String),
    Cancelled,
    Success(PathBuf),
}

/// État principal de la fenêtre de déverrouillage PDF.
pub struct PdfUnlockApp {
    selected_file: Option<PathBuf>,
    password: String,
    show_password: bool,
    status: Status,
}

impl Default for PdfUnlockApp {
    fn default() -> Self {
        Self {
            selected_file: None,
            password: String::new(),
            show_password: false,
            status: Status::Idle,
        }
    }
}

impl Drop for PdfUnlockApp {
    fn drop(&mut self) {
        // Efface le mot de passe de la mémoire à la fermeture de l'application.
        self.password.zeroize();
    }
}

impl PdfUnlockApp {
    /// Réinitialise complètement l'état pour traiter un nouveau fichier.
    fn reset(&mut self) {
        self.selected_file = None;
        self.password.zeroize();
        self.show_password = false;
        self.status = Status::Idle;
    }

    /// Ouvre le sélecteur de fichiers natif filtré sur `.pdf`.
    fn pick_pdf_file(&mut self) {
        let mut dialog = rfd::FileDialog::new()
            .set_title("Sélectionner un fichier PDF")
            .add_filter("Fichiers PDF", &["pdf"]);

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
                self.status = Status::Error(err.to_string());
                return;
            }
        };

        let suggested_name = pdf::suggested_output_name(&source_path);
        let mut save_dialog = rfd::FileDialog::new()
            .set_title("Enregistrer le PDF déverrouillé")
            .add_filter("Fichiers PDF", &["pdf"])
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
                self.status = Status::Error(err.to_string());
            }
        }
    }
}

impl eframe::App for PdfUnlockApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let panel_frame = egui::Frame::central_panel(ui.style())
            .inner_margin(egui::Margin::same(20));

        egui::CentralPanel::default()
            .frame(panel_frame)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 10.0);

                // En-tête sobre
                ui.heading("Déverrouiller un PDF");
                ui.label(
                    egui::RichText::new("100 % local et hors ligne — aucun fichier n'est envoyé.")
                        .small()
                        .weak(),
                );
                ui.add_space(4.0);
                ui.separator();
                ui.add_space(4.0);

                // 1. Sélection du fichier PDF
                ui.horizontal(|ui| {
                    if ui
                        .add(
                            egui::Button::new("Sélectionner un PDF")
                                .min_size(egui::vec2(150.0, 28.0)),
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
                                .unwrap_or("Fichier sélectionné");
                            ui.label(egui::RichText::new(file_name).strong())
                                .on_hover_text(path.display().to_string());
                        }
                        None => {
                            ui.label(egui::RichText::new("Aucun fichier sélectionné").weak());
                        }
                    }
                });

                let has_file = self.selected_file.is_some();

                // 2. Champ de saisie du mot de passe (masqué + option afficher/masquer)
                ui.add_space(4.0);
                ui.label("Mot de passe");

                let mut submit_via_enter = false;
                ui.horizontal(|ui| {
                    let toggle_width = 76.0;
                    let input_width = (ui.available_width() - toggle_width - 8.0).max(160.0);

                    let response = ui.add_enabled(
                        has_file,
                        egui::TextEdit::singleline(&mut self.password)
                            .password(!self.show_password)
                            .hint_text("Saisissez le mot de passe du PDF")
                            .desired_width(input_width),
                    );

                    if has_file
                        && response.lost_focus()
                        && ui.input(|input| input.key_pressed(egui::Key::Enter))
                    {
                        submit_via_enter = true;
                    }

                    let toggle_label = if self.show_password {
                        "Masquer"
                    } else {
                        "Afficher"
                    };
                    if ui
                        .add_enabled(
                            has_file,
                            egui::Button::new(toggle_label)
                                .min_size(egui::vec2(toggle_width, 24.0)),
                        )
                        .clicked()
                    {
                        self.show_password = !self.show_password;
                    }
                });

                // 3. Bouton « Déverrouiller »
                ui.add_space(6.0);
                let unlock_clicked = ui
                    .add_enabled(
                        has_file,
                        egui::Button::new("Déverrouiller")
                            .min_size(egui::vec2(ui.available_width(), 34.0)),
                    )
                    .clicked();

                if unlock_clicked || submit_via_enter {
                    self.unlock_and_save();
                }

                // 4. Retour visuel discret (erreur, annulation ou succès)
                ui.add_space(6.0);
                let mut reset_requested = false;
                match &self.status {
                    Status::Idle => {}
                    Status::Cancelled => {
                        ui.label(
                            egui::RichText::new("Enregistrement annulé.")
                                .small()
                                .weak(),
                        );
                    }
                    Status::Error(message) => {
                        let dark_mode = ui.visuals().dark_mode;
                        let fill = if dark_mode {
                            egui::Color32::from_rgb(64, 24, 24)
                        } else {
                            egui::Color32::from_rgb(253, 236, 236)
                        };
                        let stroke_color = if dark_mode {
                            egui::Color32::from_rgb(165, 62, 62)
                        } else {
                            egui::Color32::from_rgb(214, 102, 102)
                        };
                        let text_color = if dark_mode {
                            egui::Color32::from_rgb(255, 195, 195)
                        } else {
                            egui::Color32::from_rgb(148, 28, 28)
                        };

                        egui::Frame::new()
                            .fill(fill)
                            .stroke(egui::Stroke::new(1.0, stroke_color))
                            .corner_radius(egui::CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.colored_label(text_color, message);
                            });
                    }
                    Status::Success(saved_path) => {
                        let dark_mode = ui.visuals().dark_mode;
                        let fill = if dark_mode {
                            egui::Color32::from_rgb(22, 54, 34)
                        } else {
                            egui::Color32::from_rgb(233, 248, 238)
                        };
                        let stroke_color = if dark_mode {
                            egui::Color32::from_rgb(56, 138, 84)
                        } else {
                            egui::Color32::from_rgb(92, 174, 120)
                        };
                        let text_color = if dark_mode {
                            egui::Color32::from_rgb(188, 242, 206)
                        } else {
                            egui::Color32::from_rgb(22, 102, 48)
                        };

                        egui::Frame::new()
                            .fill(fill)
                            .stroke(egui::Stroke::new(1.0, stroke_color))
                            .corner_radius(egui::CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.colored_label(
                                    text_color,
                                    "PDF déverrouillé et enregistré avec succès :",
                                );
                                ui.label(
                                    egui::RichText::new(saved_path.display().to_string())
                                        .small()
                                        .monospace(),
                                );
                                ui.add_space(4.0);
                                if ui.button("Recommencer avec un autre fichier").clicked() {
                                    reset_requested = true;
                                }
                            });
                    }
                }

                if reset_requested {
                    self.reset();
                }
            });
    }
}
