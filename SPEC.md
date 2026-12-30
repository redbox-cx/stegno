# Stegno: Konzept und gemeinsame Schnittstelle

Diese Datei liegt im Hauptordner des Repos und gilt für alle drei. Wer etwas in Abschnitt 5–8 ändern will, eröffnet zuerst ein Issue mit dem Label `contract`.

## 1. Ziel
Stegno ist eine Desktop-App, die Text und Dateien unauffällig in Bildern versteckt, wieder ausliest und misst, wie unauffällig das ist.

**Erfolg:** Alle drei Hypothesen der Arbeit lassen sich mit der App messen, und jemand Fremdes versteckt und liest eine Nachricht ohne Hilfe.

**Nutzer:** wir drei, technikaffine Interessierte, Lehrpersonen. **Systeme:** Windows und Fedora mit Hyprland. **Sprache der App und des Codes:** Englisch.

## 2. Anforderungen

| ID | Priorität | Anforderung | Prüfung |
|---|---|---|---|
| R1 | MUST | PNG, BMP und JPEG laden | Je ein Bild öffnen → Vorschau erscheint |
| R2 | SHOULD | Bei JPEG steht ein Hinweis, dass das Ergebnis ein PNG wird | JPEG öffnen → Hinweis sichtbar |
| R3 | MUST | Dateidialog zum Öffnen und Speichern | Klick auf «Open image» → Dialog |
| R4 | SHOULD | Drag & Drop für Bilder und Dateien | Bild hineinziehen → geladen |
| R5 | MUST | Text verstecken, inklusive Umlaute und Emojis | «Grüsse 🎉» verstecken und auslesen → identisch |
| R6 | MUST | Beliebige Datei verstecken, Dateiname bleibt erhalten | PDF verstecken und auslesen → gleicher Name, öffnet sich |
| R7 | MUST | Balken zeigt, wie viel der Kapazität belegt ist | Text tippen → Balken wächst |
| R8 | MUST | Zu grosser Inhalt sperrt «Save» und nennt eine Lösung | Grosse Datei, kleines Bild → Knopf gesperrt, Tipp sichtbar |
| R9 | MUST | Stärkeregler 1–4 Bits pro Farbwert | Regler bewegen → Kapazität und dB ändern sich |
| R10 | MUST | Neben dem Regler steht der PSNR in dB mit Einstufung | Stärke 4, voll → rund 32 dB, «may be visible» |
| R11 | MUST | Optionales Passwort verschlüsselt mit AES-256-GCM | Mit Passwort verstecken → ohne Passwort nicht lesbar |
| R12 | SHOULD | Ohne Passwort steht ein Hinweis «hidden, but not encrypted» | Passwort leer → Hinweis |
| R13 | SHOULD | Schalter «Scatter» verteilt die Bits zufällig über das Bild | Schalter an, voll auslesen → Inhalt identisch |
| R14 | MUST | Live-Vorschau: Original, Ergebnis, Differenz, unterste Bits | Inhalt ändern → alle vier Bilder aktualisieren |
| R15 | MUST | Ergebnis ist immer ein PNG | Speichern → Datei ist PNG |
| R16 | MUST | Das Original wird nie überschrieben | Original als Ziel wählen → wird abgelehnt |
| R17 | MUST | Nach dem Speichern wird das PNG neu geladen und geprüft | Speichern → «Saved and verified» |
| R18 | MUST | Auslesen: Text anzeigen und kopieren | «Copy» → Text in der Zwischenablage |
| R19 | MUST | Auslesen: Datei unter Originalnamen speichern | «Save file» → Name ist vorgeschlagen |
| R20 | SHOULD | Ausgelesene Bilder direkt in der App ansehen | Verstecktes Foto auslesen → sichtbar |
| R21 | MUST | Passwortfeld beim Auslesen nur, wenn verschlüsselt | Bild ohne Passwort → kein Feld |
| R22 | MUST | Falsches Passwort und Bild ohne Nachricht geben eine klare Meldung | Falsch eingeben → Meldung, kein Absturz |
| R23 | MUST | MSE und PSNR zwischen zwei Bildern | Original und Stego laden → Werte erscheinen |
| R24 | MUST | Chi-Quadrat-Test für ein einzelnes Bild | Bild laden → p-Wert erscheint |
| R25 | MUST | Kurve: p über 1–100 % des Bildes | Halb gefülltes Bild → Kurve fällt nach etwa 50 % |
| R26 | MUST | Fenster friert bei langen Berechnungen nicht ein | 12-Megapixel-Foto laden → Fenster bleibt bedienbar |
| R27 | MUST | Läuft auf Windows ohne Rust-Installation | `.exe` auf fremdem PC starten |
| R28 | MUST | Läuft auf Fedora mit Hyprland | Programm starten → Fenster erscheint |

**Nicht in Version 1:** Experiment-Tab und Messprogramm (kommt später als eigenes Programm auf Basis von `stegno-core`), Schutz gegen erneutes Komprimieren (WhatsApp usw.), Konten, Server.

## 3. Wie der Stärkeregler und Dezibel zusammenhängen
Der PSNR misst, wie stark sich zwei Bilder unterscheiden. **Hoher Wert = kaum verändert.**

`MSE = Summe((original - stego)²) / Anzahl Farbwerte` (bei Farbbildern also durch 3 · Breite · Höhe)
`PSNR = 10 · log10(255² / MSE)`

| Stärke (Bits) | PSNR bei vollem Bild | Kapazität bei 1920 × 1080 | Anzeige |
|---|---|---|---|
| 1 | 51.1 dB | 777 560 Bytes | not visible |
| 2 | 44.2 dB | 1 555 120 Bytes | not visible |
| 3 | 37.9 dB | 2 332 680 Bytes | may be visible |
| 4 | 31.8 dB | 3 110 240 Bytes | may be visible |

Nur halb gefüllt sind es rund 3 dB mehr, bei 10 % rund 10 dB mehr. Einstufung in der App: ab 40 dB «not visible», 30–40 dB «may be visible», unter 30 dB «visible». Identische Bilder: «identical» statt einer Zahl.

## 4. Aufbau

```text
crates/stegno-core/src/     Logik, keine Oberfläche
  error.rs       alle Fehler
  carrier.rs     Bild laden und speichern
  lsb.rs         Bits einbetten und auslesen
  format.rs      Header, Inhalt, Kapazität
  crypto.rs      Argon2id, AES-256-GCM, Zufall
  stego.rs       setzt alles zusammen: hide, peek, reveal
  analysis.rs    MSE, PSNR, Bitebene, Differenz
  chi_square.rs  Chi-Quadrat-Test und Kurve
crates/stegno-gui/src/      Fenster (egui / eframe)
  main.rs, app.rs           Start, Tab-Leiste
  theme.rs, widgets.rs      Farben und gemeinsame Bauteile
  worker.rs                 Berechnungen im Hintergrund
  tab_hide.rs, tab_reveal.rs, tab_analysis.rs
```

`experiment.rs` und `tab_experiment.rs` werden gelöscht.

### Abhängigkeiten (geprüft, passen zusammen)

```toml
# stegno-core
aes-gcm = "=0.11.1"
argon2 = "=0.6.0"
getrandom = "=0.4.4"
image = { version = "=0.25.10", default-features = false, features = ["png", "jpeg", "bmp"] }
rand_chacha = "=0.10.0"
statrs = { version = "=0.19.1", default-features = false, features = ["std"] }

# stegno-gui
eframe = "=0.37.0"
egui_plot = "=0.38.0"   # 0.39 passt NICHT zu eframe 0.37
rfd = "=0.18.0"
stegno-core = { version = "0.1.0", path = "../stegno-core" }
```

Im Haupt-`Cargo.toml` zusätzlich, sonst ist die App im Debug-Modus bei grossen Bildern sehr langsam:

```toml
[profile.dev.package.stegno-core]
opt-level = 2
```

## 5. Schnittstelle `stegno-core` (verbindlich)

```rust
// error.rs
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StegnoError {
    ImageLoad(String),
    ImageSave(String),
    ImageTooSmall,
    TooLarge { needed: usize, available: usize },
    NoHiddenData,
    UnsupportedVersion(u8),
    PasswordRequired,
    WrongPasswordOrDamaged,
    Damaged,
    InvalidStrength(u8),
    SizeMismatch,
    Crypto(String),
}
pub type Result<T> = std::result::Result<T, StegnoError>;

// carrier.rs
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Carrier {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,            // R,G,B,R,G,B,... zeilenweise
    pub alpha: Option<Vec<u8>>,  // nur falls das Bild Transparenz hat, nie verändert
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SourceFormat { Png, Bmp, Jpeg }
impl Carrier {
    pub fn load(path: &Path) -> Result<(Carrier, SourceFormat)>;
    pub fn save_png(&self, path: &Path) -> Result<()>;
}

// lsb.rs
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Order { Sequential, Scattered { seed: [u8; 32] } }
pub fn embed(values: &mut [u8], data: &[u8], bits: u8, order: &Order) -> Result<()>;
pub fn extract(values: &[u8], len: usize, bits: u8, order: &Order) -> Result<Vec<u8>>;

// format.rs
pub const HEADER_LEN: usize = 40;
pub const HEADER_VALUES: usize = 320;
pub const TAG_LEN: usize = 16;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode { Sequential, Scattered }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Header {
    pub mode: Mode,
    pub bits: u8,
    pub encrypted: bool,
    pub salt: [u8; 16],
    pub nonce: [u8; 12],
    pub payload_len: u32,
}
impl Header {
    pub fn to_bytes(&self) -> [u8; HEADER_LEN];
    pub fn from_bytes(bytes: &[u8; HEADER_LEN]) -> Result<Header>;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Content { Text(String), File { name: String, data: Vec<u8> } }
impl Content {
    pub fn encode(&self) -> Vec<u8>;
    pub fn decode(bytes: &[u8]) -> Result<Content>;
    pub fn encoded_len(&self) -> usize;
}
pub fn capacity(value_count: usize, bits: u8, encrypted: bool) -> usize;

// crypto.rs
pub struct Keys { pub encryption: [u8; 32], pub scatter: [u8; 32] }
pub fn random_bytes<const N: usize>() -> Result<[u8; N]>;
pub fn derive_keys(password: &str, salt: &[u8; 16]) -> Result<Keys>;
pub fn encrypt(key: &[u8; 32], nonce: &[u8; 12], plain: &[u8], aad: &[u8]) -> Result<Vec<u8>>;
pub fn decrypt(key: &[u8; 32], nonce: &[u8; 12], cipher: &[u8], aad: &[u8]) -> Result<Vec<u8>>;

// stego.rs
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HideOptions { pub password: Option<String>, pub bits: u8, pub mode: Mode }
pub fn hide(cover: &Carrier, content: &Content, options: &HideOptions) -> Result<Carrier>;
pub fn peek(stego: &Carrier) -> Result<Header>;
pub fn reveal(stego: &Carrier, password: Option<&str>) -> Result<Content>;

// analysis.rs
pub fn mse(original: &[u8], stego: &[u8]) -> Result<f64>;
pub fn psnr(mse: f64) -> f64;                       // mse 0 → f64::INFINITY
pub fn bit_plane(values: &[u8], bit: u8) -> Vec<u8>; // Bit 0 → 0, Bit 1 → 255
pub fn difference(original: &[u8], stego: &[u8], gain: u8) -> Result<Vec<u8>>;

// chi_square.rs
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChiSquare { pub chi_square: f64, pub degrees_of_freedom: usize, pub p: f64 }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CurvePoint { pub percent: u8, pub p: Option<f64> }
pub fn test(values: &[u8]) -> Option<ChiSquare>;
pub fn curve(values: &[u8]) -> Vec<CurvePoint>;     // 100 Punkte: erste 1 %, 2 %, ... 100 %
```

## 6. Datenformat (verbindlich)

**Header, 40 Bytes.** Er steht immer fortlaufend mit 1 Bit in den ersten 320 Farbwerten:

| Byte | Inhalt |
|---|---|
| 0–3 | `STG1` |
| 4 | Version = 1 |
| 5 | Modus: 0 = Sequential, 1 = Scattered |
| 6 | Bits pro Farbwert: 1–4 |
| 7 | Verschlüsselt: 0 oder 1 |
| 8–23 | Salt, immer zufällig |
| 24–35 | Nonce, zufällig; ohne Passwort 0 |
| 36–39 | Länge der Nutzdaten, u32 little-endian, inklusive 16 Byte Tag |

**Inhalt (`Content::encode`):** Art (1 Byte: 0 = Text, 1 = Datei), Länge des Namens (u16 little-endian), Name (UTF-8), Daten. Bei Text ist die Namenslänge 0. Mit Passwort sind auch Art und Dateiname verschlüsselt.

**Bits:** Jedes Byte vom höchsten zum niedrigsten Bit. Je `bits` Bits ersetzen die untersten Bits eines Farbwerts. Reicht der letzte Block nicht, wird rechts mit 0 aufgefüllt. Nutzdaten beginnen ab Farbwert 320.

**Kapazität:** `floor((Farbwerte - 320) * bits / 8)`, mit Passwort minus 16. Nie unter 0. Das ist die maximale Länge von `Content::encode`.

**Verschlüsselung:** Argon2id (Version 0x13, 65536 KiB, 3 Durchläufe, 1 Lane) erzeugt 64 Bytes: 0–31 = AES-Schlüssel, 32–63 = Scatter-Seed. AES-256-GCM mit den 40 Header-Bytes als AAD. Ein leeres Passwort gilt als kein Passwort.

**Scatter:** Der Seed kommt aus dem Passwort und dem zufälligen Salt. Darum ist das Muster bei jedem Bild anders, und niemand muss den Seed notieren. Ohne Passwort ist der Seed Salt + Salt (32 Bytes); das verteilt nur und schützt nicht. Reihenfolge über die n Farbwerte ab 320, mit `ChaCha20Rng::from_seed(seed)`:

```text
idx = [0, 1, ..., n-1]          (u32)
für i in 0..benötigte_Blöcke:
    j = i + ((next_u64 als u128 * (n - i)) >> 64)
    vertausche idx[i] und idx[j]
    Block i kommt in Farbwert idx[i]
```

**Auslesen prüft vor dem Lesen,** ob die Länge ins Bild passt, sonst `Damaged`. Fehlt `STG1`: `NoHiddenData`.

## 7. Chi-Quadrat (verbindlich)
Alle Farbwerte zusammen, Häufigkeit `H(0..255)`. Für i = 0..127: `n = H(2i)`, `n* = (H(2i) + H(2i+1)) / 2`.

1. Von i = 0 aufwärts `n` und `n*` aufsummieren, bis die Summe von `n*` grösser als 4 ist. Dann ist die Kategorie fertig und die Summen beginnen neu.
2. Bleibt am Schluss ein Rest, wird er zur letzten fertigen Kategorie addiert.
3. Weniger als 2 Kategorien → `None`.
4. `χ² = Summe((n - n*)² / n*)`, Freiheitsgrade = Kategorien - 1, `p = 1 - F(χ²)`.

p nahe 1 heisst: wahrscheinlich ist etwas eingebettet. Es ist kein Beweis, auch unveränderte Bilder können hohe Werte haben. So muss es die App auch formulieren.

## 8. Prüfwerte (Pflicht als Tests)

| Teil | Eingabe | Ergebnis |
|---|---|---|
| lsb | 8 Farbwerte 200, Daten `0b10110010`, 1 Bit | 201 200 201 201 200 200 201 200 |
| lsb | 3 Farbwerte 200, Daten `0b10110010`, 3 Bits | 205 204 204 |
| analysis | 200 117 54 gegen 201 116 55 | MSE 1.0, PSNR 48.1308 dB |
| analysis | Zufallsbits, volles Bild, 1 Bit | 51.1 dB, ± 0.2 |
| chi_square | Wert×Anzahl: 10×30, 11×10, 20×12, 21×20, 30×25, 31×25 | χ² 6.0, 2 Freiheitsgrade, p 0.0497871 |
| chi_square | dasselbe plus 40×2, 41×1 | χ² 6.0094340, 2 Freiheitsgrade, p 0.0495528 |
| format | 1920 × 1080, 1 Bit, ohne und mit Passwort | 777 560 und 777 544 |
| stego | Text und Datei, 1–4 Bits, beide Modi, mit und ohne Passwort | hide → PNG → reveal ist identisch |

## 9. Schnittstelle `stegno-gui` (verbindlich)

```rust
// jeder Tab: eigener Zustand, eine Methode
#[derive(Default)] pub struct HideTab { /* ... */ }      // ebenso RevealTab, AnalysisTab
impl HideTab { pub fn ui(&mut self, ui: &mut egui::Ui) }

// worker.rs
pub struct Job<T> { /* mpsc::Receiver<T> */ }
impl<T: Send + 'static> Job<T> {
    pub fn spawn(ctx: &egui::Context, work: impl FnOnce() -> T + Send + 'static) -> Self;
    pub fn poll(&mut self) -> Option<T>;   // Some genau einmal, wenn fertig
}

// theme.rs
pub fn apply(ctx: &egui::Context);         // dunkel; alle Farben und Abstände nur hier

// widgets.rs
pub enum MessageKind { Info, Success, Warning, Error }
pub fn message(ui: &mut egui::Ui, kind: MessageKind, text: &str);
pub fn capacity_bar(ui: &mut egui::Ui, used: usize, total: usize);
pub fn password_field(ui: &mut egui::Ui, password: &mut String, visible: &mut bool);
pub fn image_tile(ui: &mut egui::Ui, title: &str, texture: Option<&egui::TextureHandle>);
pub fn dropped_paths(ui: &egui::Ui) -> Vec<std::path::PathBuf>;
```

## 10. Design (vorläufig)
Dunkel, ruhig, modern, schlicht. Übersicht kommt vor Funktionen. Vorbilder: Claude-App, Discord, Proton Mail. Genaue Farben und Abstände folgen mit Mattis Referenzen, darum stehen sie nur in `theme.rs`. Hide-Tab: links Eingaben, rechts vier Vorschaubilder im 2×2-Raster. Fachbegriffe (PSNR, chi-square) haben eine kurze Erklärung beim Darüberfahren.

## 11. Risiken

| Risiko | Schutz |
|---|---|
| Nachricht nicht mehr lesbar | R17, Tests aus Abschnitt 8 |
| Original überschrieben | R16 |
| Falsche Messwerte | Prüfwerte aus Abschnitt 8 |
| Absturz bei der Präsentation | Kein `unwrap()` auf Eingaben, jeder Fehler wird angezeigt |
| Drag & Drop geht unter Wayland nicht (Fensterbibliothek winit 0.30 kann es dort nicht) | Dateidialog funktioniert immer. Mit `WAYLAND_DISPLAY= stegno-gui` läuft die App über XWayland, dort ist Datei-Drop vorgesehen. Auf Hyprland testen |
| Kein Dateidialog unter Hyprland | Paket `xdg-desktop-portal-gtk` installieren |

## 12. Offene Punkte
- Exaktes Design, wartet auf Referenzen (R14, Abschnitt 10)
- Messprogramm: Umfang und Datum
- Welche freien Testbilder, mit Quelle und Lizenz

## 13. Regeln fürs Bauen
- Gegen die R-IDs bauen. Nicht zusammenlegen, umbenennen oder neu nummerieren.
- Ist etwas unmöglich oder widerspricht es sich: stoppen und die R-IDs nennen.
- Keine Funktionen ohne R-ID einbauen, ohne sie als Extra aufzulisten.
- Am Ende eine Tabelle: ID | done / partial / skipped | Dateien.
