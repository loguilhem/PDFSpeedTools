# PDF Speed Tools

Utilitaire desktop minimaliste, **100 % local et hors ligne**, écrit en **Rust** (`eframe` / `egui`, `rfd`, `lopdf`), permettant de retirer la protection par mot de passe d'un fichier PDF dont vous connaissez le mot de passe.

## Fonctionnement & sécurité

- **100 % local** : aucune requête réseau, aucune télémétrie, aucune persistance d'état sur disque.
- **Confidentialité du mot de passe** : aucun log du mot de passe ; le tampon mémoire est effacé via `zeroize` après enregistrement, lors d'une réinitialisation et à la fermeture de l'application.
- **Architecture** :
  - `src/pdf.rs` : logique métier (déchiffrement, gestion des erreurs, nommage `<nom_original>_unlocked.pdf`, sauvegarde, tests unitaires).
  - `src/app.rs` : interface graphique minimaliste (`eframe::App`).
  - `src/main.rs` : point d'entrée natif.

### Chiffrements PDF pris en charge (`lopdf`)

| Algorithme | Version / Révision PDF | Support |
| --- | --- | --- |
| **RC4-40** | V1 / R2 (PDF 1.4) | Oui |
| **RC4-128** | V2 / R3, V4 / R4 (`V2`) | Oui |
| **AES-128** | V4 / R4 (`AESV2`) | Oui |
| **AES-256** | V5 / R5 (Adobe) & V5 / R6 (PDF 2.0 / `AESV3`) | Oui |
| **Mot de passe utilisateur & propriétaire** | Gestionnaire `/Standard` | Oui |
| **Certificats (`Adobe.PubSec`), DRM tiers** | Gestionnaires non standards | Non (erreur claire affichée sans plantage) |

---

## Prérequis

- **Rust stable ≥ 1.95** (`rustup update stable`).
- **Sous Linux (compilation)** : bibliothèques graphiques/fenêtrage OpenGL/X11/Wayland.
  - **Debian / Ubuntu** :
    ```bash
    sudo apt update
    sudo apt install build-essential pkg-config libxkbcommon-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libgl1-mesa-dev
    ```
  - **Fedora** :
    ```bash
    sudo dnf install gcc pkgconf-pkg-config libxkbcommon-devel libxcb-devel mesa-libGL-devel
    ```
  - *(Exécution Linux)* : `rfd` utilise par défaut les portails natifs (`xdg-desktop-portal`, déjà présents sur GNOME/KDE/Wayland modernes).

---

## 1. Lancer en local

```bash
cargo run --release
```

Exécuter les tests unitaires (RC4-128, AES-128, AES-256, PDF non chiffré et corrompu) :

```bash
cargo test
```

---

## 2. Compiler le binaire Windows (`.exe`)

### En natif depuis Windows

```powershell
cargo build --release
```

Le binaire est généré dans : `target\release\pdf-speed-tools.exe` (lancé sans fenêtre console grâce à `windows_subsystem = "windows"`, et lié statiquement au runtime C++ via `.cargo/config.toml` pour être 100 % autonome sans `vcruntime140.dll`).

### Via cross-compilation depuis Linux (MinGW)

Installer le compilateur MinGW et la cible Rust :

```bash
# Debian / Ubuntu
sudo apt install mingw-w64
# Fedora
# sudo dnf install mingw64-gcc

rustup target add x86_64-pc-windows-gnu
```

Compiler le `.exe` :

```bash
cargo build --release --target x86_64-pc-windows-gnu
```

Le binaire est généré dans : `target/x86_64-pc-windows-gnu/release/pdf-speed-tools.exe`.

---

## 3. Générer le paquet Debian / Ubuntu (`.deb`)

La configuration `[package.metadata.deb]` est déjà définie dans `Cargo.toml`.

```bash
cargo install cargo-deb
cargo deb
```

Le paquet est généré dans `target/debian/pdf-speed-tools_0.1.0-1_amd64.deb` (selon l'architecture).

Installation locale :

```bash
sudo apt install ./target/debian/pdf-speed-tools_*.deb
```

---

## 4. Générer le paquet Fedora (`.rpm`)

La configuration `[package.metadata.generate-rpm]` est déjà définie dans `Cargo.toml`.

```bash
cargo install cargo-generate-rpm
cargo build --release
cargo generate-rpm
```

Le paquet est généré dans `target/generate-rpm/pdf-speed-tools-0.1.0-1.x86_64.rpm` (selon l'architecture).

Installation locale :

```bash
sudo dnf install ./target/generate-rpm/pdf-speed-tools-*.rpm
```
