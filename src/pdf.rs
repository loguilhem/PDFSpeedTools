//! Logique métier de déchiffrement et de sauvegarde des fichiers PDF.
//!
//! Tout le traitement s'effectue strictement en local (aucun accès réseau)
//! et aucun mot de passe n'est jamais journalisé.
//!
//! ## Algorithmes pris en charge via `lopdf`
//! - **RC4-40** (PDF 1.4 — V1 / R2)
//! - **RC4-128** (PDF 1.4–1.5 — V2 / R3 et V4 / R4 avec filtre `V2`)
//! - **AES-128** (PDF 1.5–1.7 — V4 / R4 avec filtre `AESV2`)
//! - **AES-256** (Extension Adobe V5 / R5 et PDF 2.0 ISO 32000-2 V5 / R6 avec filtre `AESV3`)
//! - **Mot de passe utilisateur** (ouverture) et **mot de passe propriétaire** (restrictions)
//!
//! ## Limites connues
//! - Seul le gestionnaire de sécurité standard par mot de passe (`/Filter /Standard`)
//!   est supporté par `lopdf`.
//! - Les protections par certificat (`Adobe.PubSec`), DRM propriétaires ou schémas
//!   non standards renvoient une erreur propre (`PdfError::UnsupportedEncryption`)
//!   sans faire planter l'application.

use std::fmt;
use std::path::Path;

use lopdf::Document;
use lopdf::encryption::DecryptionError;

/// Erreurs métier renvoyées lors du déverrouillage ou de l'enregistrement d'un PDF.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PdfError {
    /// Impossible de lire le fichier source sur le disque.
    IoRead(String),
    /// Impossible d'écrire le fichier déverrouillé sur le disque.
    IoWrite(String),
    /// Le fichier sélectionné n'est pas chiffré.
    NotEncrypted,
    /// Le mot de passe saisi est incorrect.
    InvalidPassword,
    /// Algorithme ou gestionnaire de sécurité non supporté par `lopdf`.
    UnsupportedEncryption(String),
    /// Fichier invalide, non-PDF ou structure interne corrompue.
    CorruptedPdf(String),
}

impl fmt::Display for PdfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IoRead(detail) => {
                write!(f, "Impossible de lire le fichier sélectionné ({detail}).")
            }
            Self::IoWrite(detail) => {
                write!(f, "Impossible d'enregistrer le fichier ({detail}).")
            }
            Self::NotEncrypted => {
                write!(
                    f,
                    "Ce fichier PDF n'est pas protégé par un chiffrement ou un mot de passe."
                )
            }
            Self::InvalidPassword => {
                write!(
                    f,
                    "Mot de passe incorrect. Vérifiez votre saisie et réessayez."
                )
            }
            Self::UnsupportedEncryption(detail) => {
                write!(f, "Chiffrement non pris en charge : {detail}.")
            }
            Self::CorruptedPdf(detail) => {
                write!(
                    f,
                    "Le fichier ne semble pas être un PDF valide ou est corrompu ({detail})."
                )
            }
        }
    }
}

impl std::error::Error for PdfError {}

/// Document PDF déjà déchiffré en mémoire, prêt à être enregistré sans protection.
pub struct UnlockedPdf {
    document: Document,
}

impl UnlockedPdf {
    /// Enregistre le document PDF déverrouillé vers `destination`.
    ///
    /// Le dictionnaire `/Encrypt` étant déjà retiré du trailer lors du déchiffrement,
    /// le fichier généré est enregistré en clair (non protégé).
    pub fn save_to_path(&mut self, destination: &Path) -> Result<(), PdfError> {
        // Garde défensive : s'assure qu'aucune entrée /Encrypt ne subsiste dans le trailer.
        self.document.trailer.remove(b"Encrypt");
        self.document
            .save(destination)
            .map(|_| ())
            .map_err(|err| PdfError::IoWrite(err.to_string()))
    }
}

/// Charge et déchiffre un fichier PDF à l'aide du mot de passe fourni.
///
/// Prend en charge aussi bien le mot de passe utilisateur (ouverture du fichier)
/// que le mot de passe propriétaire (restrictions d'impression/édition).
///
/// # Sécurité
/// Le mot de passe n'est jamais écrit dans les logs ni inclus dans les messages d'erreur.
pub fn unlock_pdf(source_path: &Path, password: &str) -> Result<UnlockedPdf, PdfError> {
    let mut document = Document::load_with_password(source_path, password)
        .map_err(map_lopdf_error)?;

    // Si le document n'était pas chiffré à l'origine, on informe clairement l'utilisateur.
    if !document.was_encrypted() && !document.is_encrypted() {
        return Err(PdfError::NotEncrypted);
    }

    // Garde défensive : si `load_with_password` a laissé le document chiffré,
    // on force explicitement la passe de déchiffrement en place.
    if document.is_encrypted() {
        document.decrypt(password).map_err(map_lopdf_error)?;
    }

    if document.is_encrypted() {
        return Err(PdfError::UnsupportedEncryption(
            "le document reste chiffré après la tentative de déverrouillage".to_owned(),
        ));
    }

    Ok(UnlockedPdf { document })
}

/// Construit le nom de fichier suggéré `<nom_original>_unlocked.pdf`.
pub fn suggested_output_name(source_path: &Path) -> String {
    let stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("document");

    format!("{stem}_unlocked.pdf")
}

/// Retourne le dossier parent du fichier source, lorsqu'il existe et n'est pas vide.
pub fn suggested_output_dir(source_path: &Path) -> Option<&Path> {
    source_path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
}

/// Convertit une erreur interne `lopdf::Error` en erreur métier lisible pour l'interface.
fn map_lopdf_error(err: lopdf::Error) -> PdfError {
    match err {
        lopdf::Error::InvalidPassword => PdfError::InvalidPassword,
        lopdf::Error::NotEncrypted => PdfError::NotEncrypted,
        lopdf::Error::UnsupportedSecurityHandler(handler) => {
            let name = String::from_utf8_lossy(&handler);
            PdfError::UnsupportedEncryption(format!(
                "gestionnaire de sécurité « {name} » non supporté (seul le gestionnaire Standard par mot de passe est pris en charge)"
            ))
        }
        lopdf::Error::Decryption(dec_err) => match dec_err {
            DecryptionError::IncorrectPassword
            | DecryptionError::Padding
            | DecryptionError::StringPrep(_) => PdfError::InvalidPassword,
            DecryptionError::MissingEncryptDictionary => PdfError::NotEncrypted,
            DecryptionError::UnsupportedEncryption => PdfError::UnsupportedEncryption(
                "schéma de chiffrement non implémenté par lopdf".to_owned(),
            ),
            DecryptionError::UnsupportedVersion => PdfError::UnsupportedEncryption(
                "version de chiffrement PDF non prise en charge".to_owned(),
            ),
            DecryptionError::UnsupportedRevision => PdfError::UnsupportedEncryption(
                "révision de chiffrement PDF non prise en charge".to_owned(),
            ),
            other => PdfError::CorruptedPdf(format!(
                "métadonnées de chiffrement invalides ({other})"
            )),
        },
        lopdf::Error::Unimplemented(feature) => PdfError::UnsupportedEncryption(format!(
            "fonctionnalité PDF non prise en charge ({feature})"
        )),
        lopdf::Error::IO(io_err) => PdfError::IoRead(io_err.to_string()),
        other => PdfError::CorruptedPdf(other.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU64, Ordering};

    use lopdf::encryption::crypt_filters::{Aes128CryptFilter, Aes256CryptFilter, CryptFilter};
    use lopdf::encryption::{EncryptionState, EncryptionVersion, Permissions};
    use lopdf::{Dictionary, Object, Stream, dictionary};

    use super::*;

    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_pdf_path(label: &str) -> PathBuf {
        let id = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        std::env::temp_dir().join(format!("pdf_speed_tools_test_{pid}_{id}_{label}.pdf"))
    }

    fn build_minimal_pdf() -> Document {
        let mut doc = Document::with_version("1.7");
        let pages_id = doc.new_object_id();
        let content_id = doc.add_object(Stream::new(dictionary! {}, b"BT ET".to_vec()));
        let page_id = doc.add_object(dictionary! {
            "Type" => Object::Name(b"Page".to_vec()),
            "Parent" => Object::Reference(pages_id),
            "Contents" => Object::Reference(content_id),
            "MediaBox" => Object::Array(vec![
                Object::Integer(0),
                Object::Integer(0),
                Object::Integer(595),
                Object::Integer(842),
            ]),
        });
        let pages = Dictionary::from_iter([
            ("Type", Object::Name(b"Pages".to_vec())),
            ("Kids", Object::Array(vec![Object::Reference(page_id)])),
            ("Count", Object::Integer(1)),
        ]);
        doc.objects.insert(pages_id, Object::Dictionary(pages));
        let catalog_id = doc.add_object(dictionary! {
            "Type" => Object::Name(b"Catalog".to_vec()),
            "Pages" => Object::Reference(pages_id),
        });
        doc.trailer.set("Root", Object::Reference(catalog_id));
        doc.trailer.set(
            "ID",
            Object::Array(vec![
                Object::string_literal("0123456789abcdef"),
                Object::string_literal("0123456789abcdef"),
            ]),
        );
        doc
    }

    #[test]
    fn suggested_output_name_appends_unlocked_suffix() {
        assert_eq!(
            suggested_output_name(Path::new("/tmp/contrat.pdf")),
            "contrat_unlocked.pdf"
        );
        assert_eq!(
            suggested_output_name(Path::new("facture.2026.PDF")),
            "facture.2026_unlocked.pdf"
        );
    }

    #[test]
    fn unencrypted_pdf_returns_not_encrypted_error() {
        let path = temp_pdf_path("plain");
        let mut doc = build_minimal_pdf();
        doc.save(&path).expect("save plain pdf");

        let result = unlock_pdf(&path, "secret");
        let _ = std::fs::remove_file(&path);

        assert!(matches!(result, Err(PdfError::NotEncrypted)));
    }

    #[test]
    fn corrupted_file_returns_corrupted_pdf_error() {
        let path = temp_pdf_path("corrupted");
        std::fs::write(&path, b"not a valid pdf file").expect("write garbage");

        let result = unlock_pdf(&path, "secret");
        let _ = std::fs::remove_file(&path);

        assert!(matches!(result, Err(PdfError::CorruptedPdf(_))));
    }

    #[test]
    fn unlocks_rc4_128_pdf_with_user_or_owner_password() {
        let source = temp_pdf_path("rc4_src");
        let dest = temp_pdf_path("rc4_out");

        let mut doc = build_minimal_pdf();
        let state = EncryptionState::try_from(EncryptionVersion::V2 {
            document: &doc,
            owner_password: "owner-password",
            user_password: "user-password",
            key_length: 128,
            permissions: Permissions::PRINTABLE,
        })
        .expect("build RC4-128 encryption state");
        doc.encrypt(&state).expect("encrypt RC4-128");
        doc.save(&source).expect("save RC4-128 pdf");

        assert!(matches!(
            unlock_pdf(&source, "wrong-password"),
            Err(PdfError::InvalidPassword)
        ));

        // Déverrouillage avec le mot de passe utilisateur
        let mut unlocked = unlock_pdf(&source, "user-password").expect("unlock with user pass");
        unlocked.save_to_path(&dest).expect("save unlocked rc4");

        let reloaded = Document::load(&dest).expect("reload unlocked rc4");
        assert!(!reloaded.is_encrypted());
        assert!(!reloaded.was_encrypted());

        // Déverrouillage avec le mot de passe propriétaire
        assert!(unlock_pdf(&source, "owner-password").is_ok());

        let _ = std::fs::remove_file(&source);
        let _ = std::fs::remove_file(&dest);
    }

    #[test]
    fn unlocks_aes_128_and_aes_256_pdfs() {
        // AES-128 (V4 / R4)
        let aes128_src = temp_pdf_path("aes128_src");
        let aes128_out = temp_pdf_path("aes128_out");
        {
            let mut doc = build_minimal_pdf();
            let mut filters: BTreeMap<Vec<u8>, Arc<dyn CryptFilter>> = BTreeMap::new();
            filters.insert(b"StdCF".to_vec(), Arc::new(Aes128CryptFilter));
            let state = EncryptionState::try_from(EncryptionVersion::V4 {
                document: &doc,
                encrypt_metadata: true,
                crypt_filters: filters,
                stream_filter: b"StdCF".to_vec(),
                string_filter: b"StdCF".to_vec(),
                owner_password: "owner-aes128",
                user_password: "user-aes128",
                permissions: Permissions::PRINTABLE,
            })
            .expect("build AES-128 state");
            doc.encrypt(&state).expect("encrypt AES-128");
            doc.save(&aes128_src).expect("save AES-128");

            assert!(matches!(
                unlock_pdf(&aes128_src, "bad"),
                Err(PdfError::InvalidPassword)
            ));
            let mut unlocked = unlock_pdf(&aes128_src, "user-aes128").expect("unlock AES-128");
            unlocked.save_to_path(&aes128_out).expect("save unlocked AES-128");
            let reloaded = Document::load(&aes128_out).expect("reload AES-128");
            assert!(!reloaded.is_encrypted());
            assert!(!reloaded.was_encrypted());
        }
        let _ = std::fs::remove_file(&aes128_src);
        let _ = std::fs::remove_file(&aes128_out);

        // AES-256 (V5 / R6 — PDF 2.0)
        let aes256_src = temp_pdf_path("aes256_src");
        let aes256_out = temp_pdf_path("aes256_out");
        {
            let mut doc = build_minimal_pdf();
            let mut filters: BTreeMap<Vec<u8>, Arc<dyn CryptFilter>> = BTreeMap::new();
            filters.insert(b"StdCF".to_vec(), Arc::new(Aes256CryptFilter));
            let file_key = [0x42u8; 32];
            let state = EncryptionState::try_from(EncryptionVersion::V5 {
                encrypt_metadata: true,
                crypt_filters: filters,
                file_encryption_key: &file_key,
                stream_filter: b"StdCF".to_vec(),
                string_filter: b"StdCF".to_vec(),
                owner_password: "owner-aes256",
                user_password: "user-aes256",
                permissions: Permissions::PRINTABLE,
            })
            .expect("build AES-256 state");
            doc.encrypt(&state).expect("encrypt AES-256");
            doc.save(&aes256_src).expect("save AES-256");

            assert!(matches!(
                unlock_pdf(&aes256_src, "bad"),
                Err(PdfError::InvalidPassword)
            ));
            let mut unlocked = unlock_pdf(&aes256_src, "user-aes256").expect("unlock AES-256");
            unlocked.save_to_path(&aes256_out).expect("save unlocked AES-256");
            let reloaded = Document::load(&aes256_out).expect("reload AES-256");
            assert!(!reloaded.is_encrypted());
            assert!(!reloaded.was_encrypted());
        }
        let _ = std::fs::remove_file(&aes256_src);
        let _ = std::fs::remove_file(&aes256_out);
    }
}
