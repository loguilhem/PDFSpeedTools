//! Gestion bilingue Français / Anglais avec détection automatique de la langue de l'OS.

use crate::pdf::PdfError;

/// Langues prises en charge par l'interface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Language {
    Fr,
    En,
}

impl Language {
    /// Détecte la langue par défaut à partir des paramètres régionaux du système.
    ///
    /// Retourne `Language::Fr` si la locale commence par `fr` (ex. `fr-FR`, `fr-CA`, `fr-BE`, `fr`),
    /// et `Language::En` dans tous les autres cas.
    pub fn detect_os() -> Self {
        match sys_locale::get_locale() {
            Some(locale) => Self::from_locale_tag(&locale),
            None => Self::En,
        }
    }

    /// Résout une balise de locale (ex. `fr-FR`, `en-US`) en `Language`.
    pub fn from_locale_tag(tag: &str) -> Self {
        let lower = tag.trim().to_ascii_lowercase();
        if lower == "fr" || lower.starts_with("fr-") || lower.starts_with("fr_") {
            Self::Fr
        } else {
            Self::En
        }
    }

    /// Bascule entre français et anglais.
    pub const fn toggle(self) -> Self {
        match self {
            Self::Fr => Self::En,
            Self::En => Self::Fr,
        }
    }

    /// Libellé du bouton de bascule de langue (indique la langue cible).
    pub const fn toggle_button_label(self) -> &'static str {
        match self {
            Self::Fr => "EN",
            Self::En => "FR",
        }
    }

    pub const fn toggle_button_tooltip(self) -> &'static str {
        match self {
            Self::Fr => "Switch interface to English",
            Self::En => "Passer l'interface en français",
        }
    }

    pub const fn theme_button_label(self, dark_mode: bool) -> &'static str {
        match (self, dark_mode) {
            (Self::Fr, true) => "Mode clair",
            (Self::Fr, false) => "Mode sombre",
            (Self::En, true) => "Light mode",
            (Self::En, false) => "Dark mode",
        }
    }

    pub const fn about_button_label(self) -> &'static str {
        match self {
            Self::Fr => "À propos",
            Self::En => "About",
        }
    }

    pub const fn app_heading(self) -> &'static str {
        match self {
            Self::Fr => "Déverrouiller un PDF",
            Self::En => "Unlock a PDF",
        }
    }

    pub const fn app_subtitle(self) -> &'static str {
        match self {
            Self::Fr => "100 % local et hors ligne — aucun fichier ne quitte votre ordinateur",
            Self::En => "100% local & offline — no file ever leaves your computer",
        }
    }

    pub const fn step_file_title(self) -> &'static str {
        match self {
            Self::Fr => "1. Fichier PDF protégé",
            Self::En => "1. Protected PDF file",
        }
    }

    pub const fn select_pdf_button(self) -> &'static str {
        match self {
            Self::Fr => "Sélectionner un PDF",
            Self::En => "Select a PDF",
        }
    }

    pub const fn no_file_selected(self) -> &'static str {
        match self {
            Self::Fr => "Aucun fichier sélectionné",
            Self::En => "No file selected",
        }
    }

    pub const fn selected_file_fallback(self) -> &'static str {
        match self {
            Self::Fr => "Fichier sélectionné",
            Self::En => "Selected file",
        }
    }

    pub const fn open_dialog_title(self) -> &'static str {
        match self {
            Self::Fr => "Sélectionner un fichier PDF",
            Self::En => "Select a PDF file",
        }
    }

    pub const fn save_dialog_title(self) -> &'static str {
        match self {
            Self::Fr => "Enregistrer le PDF déverrouillé",
            Self::En => "Save unlocked PDF",
        }
    }

    pub const fn pdf_filter_label(self) -> &'static str {
        match self {
            Self::Fr => "Fichiers PDF",
            Self::En => "PDF Files",
        }
    }

    pub const fn step_password_title(self) -> &'static str {
        match self {
            Self::Fr => "2. Mot de passe",
            Self::En => "2. Password",
        }
    }

    pub const fn password_hint(self) -> &'static str {
        match self {
            Self::Fr => "Saisissez le mot de passe du PDF",
            Self::En => "Enter the PDF password",
        }
    }

    pub const fn show_password(self) -> &'static str {
        match self {
            Self::Fr => "Afficher",
            Self::En => "Show",
        }
    }

    pub const fn hide_password(self) -> &'static str {
        match self {
            Self::Fr => "Masquer",
            Self::En => "Hide",
        }
    }

    pub const fn unlock_button(self) -> &'static str {
        match self {
            Self::Fr => "Déverrouiller et enregistrer...",
            Self::En => "Unlock & Save...",
        }
    }

    pub const fn save_cancelled(self) -> &'static str {
        match self {
            Self::Fr => "Enregistrement annulé.",
            Self::En => "Save cancelled.",
        }
    }

    pub const fn success_title(self) -> &'static str {
        match self {
            Self::Fr => "PDF déverrouillé et enregistré avec succès :",
            Self::En => "PDF unlocked and saved successfully:",
        }
    }

    pub const fn reset_button(self) -> &'static str {
        match self {
            Self::Fr => "Recommencer avec un autre fichier",
            Self::En => "Start over with another file",
        }
    }

    // --- Fenêtre « À propos » / « About » ---

    pub const fn about_window_title(self) -> &'static str {
        match self {
            Self::Fr => "À propos de PDF Speed Tools",
            Self::En => "About PDF Speed Tools",
        }
    }

    pub const fn about_description(self) -> &'static str {
        match self {
            Self::Fr => {
                "Utilitaire desktop minimaliste, 100 % local et hors ligne, permettant de retirer la protection par mot de passe d'un fichier PDF. Conçu comme une démonstration de ce qu'il est possible de réaliser en moins de 10 prompts."
            }
            Self::En => {
                "Minimalist, 100% local and offline desktop utility to remove password protection from a PDF file. Built as a demonstration of what can be created in fewer than 10 prompts."
            }
        }
    }

    pub const fn about_author_label(self) -> &'static str {
        match self {
            Self::Fr => "Auteur :",
            Self::En => "Author:",
        }
    }

    pub const fn about_license_label(self) -> &'static str {
        match self {
            Self::Fr => "Licence :",
            Self::En => "License:",
        }
    }

    pub const fn about_license_note(self) -> &'static str {
        match self {
            Self::Fr => "Logiciel entièrement libre et gratuit (open source)",
            Self::En => "Completely free and open-source software",
        }
    }

    pub const fn about_ciphers_label(self) -> &'static str {
        match self {
            Self::Fr => "Chiffrements :",
            Self::En => "Ciphers:",
        }
    }

    pub const fn about_privacy_label(self) -> &'static str {
        match self {
            Self::Fr => "Confidentialité :",
            Self::En => "Privacy:",
        }
    }

    pub const fn about_privacy_value(self) -> &'static str {
        match self {
            Self::Fr => "Aucun accès réseau, aucun log du mot de passe, effacement mémoire (zeroize)",
            Self::En => "Zero network access, no password logging, memory zeroing (zeroize)",
        }
    }

    pub const fn close_button(self) -> &'static str {
        match self {
            Self::Fr => "Fermer",
            Self::En => "Close",
        }
    }

    /// Formate une erreur métier `PdfError` dans la langue active.
    pub fn format_pdf_error(self, err: &PdfError) -> String {
        match (self, err) {
            (Self::Fr, PdfError::IoRead(detail)) => {
                format!("Impossible de lire le fichier sélectionné ({detail}).")
            }
            (Self::En, PdfError::IoRead(detail)) => {
                format!("Unable to read the selected file ({detail}).")
            }
            (Self::Fr, PdfError::IoWrite(detail)) => {
                format!("Impossible d'enregistrer le fichier ({detail}).")
            }
            (Self::En, PdfError::IoWrite(detail)) => {
                format!("Unable to save the unlocked file ({detail}).")
            }
            (Self::Fr, PdfError::NotEncrypted) => {
                "Ce fichier PDF n'est pas protégé par un chiffrement ou un mot de passe.".to_owned()
            }
            (Self::En, PdfError::NotEncrypted) => {
                "This PDF file is not protected by encryption or a password.".to_owned()
            }
            (Self::Fr, PdfError::InvalidPassword) => {
                "Mot de passe incorrect. Vérifiez votre saisie et réessayez.".to_owned()
            }
            (Self::En, PdfError::InvalidPassword) => {
                "Incorrect password. Please check your input and try again.".to_owned()
            }
            (Self::Fr, PdfError::UnsupportedEncryption(detail)) => {
                format!("Chiffrement non pris en charge : {detail}.")
            }
            (Self::En, PdfError::UnsupportedEncryption(detail)) => {
                format!("Unsupported encryption: {detail}.")
            }
            (Self::Fr, PdfError::CorruptedPdf(detail)) => {
                format!("Le fichier ne semble pas être un PDF valide ou est corrompu ({detail}).")
            }
            (Self::En, PdfError::CorruptedPdf(detail)) => {
                format!("The file does not appear to be a valid PDF or is corrupted ({detail}).")
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_french_and_english_locales() {
        assert_eq!(Language::from_locale_tag("fr-FR"), Language::Fr);
        assert_eq!(Language::from_locale_tag("fr_CA"), Language::Fr);
        assert_eq!(Language::from_locale_tag("FR"), Language::Fr);
        assert_eq!(Language::from_locale_tag("en-US"), Language::En);
        assert_eq!(Language::from_locale_tag("de-DE"), Language::En);
        assert_eq!(Language::from_locale_tag(""), Language::En);
    }

    #[test]
    fn toggle_switches_between_fr_and_en() {
        assert_eq!(Language::Fr.toggle(), Language::En);
        assert_eq!(Language::En.toggle(), Language::Fr);
    }
}
