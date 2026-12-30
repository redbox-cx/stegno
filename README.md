# Stegno

**Unnoticed encryption through image manipulation.**

Stegno hides text and files inconspicuously inside images, reads them back and
measures how inconspicuous the result is.

Interdisciplinary project (IDPA) in computer science and mathematics at the
bwd Bern vocational baccalaureate school (IMS, class IM24A).

> **Status:** project skeleton. The window, the tabs and the interface of every
> module exist, the functionality is still to be built. The binding
> specification is [SPEC.md](SPEC.md) (in German).

## The idea

- **Encryption** makes a message *unreadable*.
- **Steganography** makes a message *invisible*.
- **Stegno does both.**

1. **Encrypt (optional).** If a password is given, the content is encrypted
   with AES-256-GCM. The key is derived from the password with Argon2id.
   Without the password it cannot be read.
2. **Hide.** The bits are written into the least significant
   bits (LSB) of the pixels' colour values. Changing a colour value by 1 out
   of 255 is invisible to the eye.
3. **Reveal.** The receiver opens the image, enters the password if there is
   one, and gets the text or file back.

AES protects the *content*, it does not make the content harder to detect.
Encrypted data looks like random noise, and when it is embedded sequentially,
the chi-square test finds it even more easily than plain text. This links
cryptography, steganography and statistics in this project.

### Strength slider

The user chooses how many bits per colour channel are used (1 to 4). The
app immediately shows the new capacity, the PSNR value and how the image
changes. More bits mean more capacity but more visible changes
(trade-off described by Cheddad).

### Analysis (maths part)

- **PSNR / MSE:** how much the image was changed, in dB.
- **Visual attack:** shows only the lowest bit plane of the image. In a
  normal photo it still shows the motif, embedded data looks like noise.
- **Chi-square attack:** statistical test whether an image (without the
  original) probably contains hidden data. Shown as a curve of p over the
  analysed part of the image. A high value is no proof, unchanged images can
  have one too.

## Planned features

**Hide**
- Load PNG, BMP or JPEG (file dialog or drag & drop); output is always PNG and
  the original is never overwritten.
- Text (UTF-8, umlauts and emojis) or any file, with an optional password.
- Strength slider: 1 to 4 bits per colour value, with the PSNR next to it.
- Bar that shows how much of the capacity is used.
- "Scatter" switch: spreads the bits over the whole image, with or without a
  password.
- Live preview: original, result, difference, lowest bits.

**Reveal**
- Strength and mode are read from the header, the user only enters the password,
  and only if there is one.
- Show and copy text, save files under their original name, view images directly.
- Wrong password or no hidden data gives a clear error, never a crash.

**Analysis**
- MSE and PSNR between two images, lowest bits, chi-square test with curve.

**Not a goal:** protection against modern machine-learning detection,
surviving recompression (WhatsApp, Instagram, ...), user accounts or servers.
Stegno works fully offline and never stores or logs passwords.

## How the data is stored

```text
[magic "STG1" 4][version 1][mode 1][bits per channel 1][encrypted 1]
[salt 16][nonce 12][payload length 4][payload n]          (sizes in bytes)
```

- The 40-byte header is always written sequentially with 1 bit per colour
  value, so the receiver can read the settings before anything else.
- The payload contains the kind (text or file), the file name and the data. It
  uses the remaining colour values with k bits each, either sequentially or in a
  pseudo-random order (scattered).
- Capacity: `N = width * height * 3 - 320` free colour values,
  maximum payload = `floor(N * k / 8)` bytes, minus 16 when encrypted.
- Only lossless formats keep the hidden bits. JPEG compression destroys them,
  therefore the result is always saved as PNG.

## Project structure

```text
stegno/
├── SPEC.md                 requirements, interface, data format
├── AGENTS.md               rules for coding agents
├── Cargo.toml              workspace
├── .github/workflows/      checks on Linux and Windows
└── crates/
    ├── stegno-core/        library: all logic, no user interface, tested with cargo test
    │   └── src/
    │       ├── lib.rs
    │       ├── error.rs        StegnoError, readable error messages
    │       ├── carrier.rs      load and save images
    │       ├── lsb.rs          embed / extract, k bits, sequential / scattered
    │       ├── format.rs       header, content, capacity
    │       ├── crypto.rs       Argon2id, AES-256-GCM, random bytes
    │       ├── stego.rs        puts it together: hide, peek, reveal
    │       ├── analysis.rs     MSE, PSNR, bit plane, difference image
    │       └── chi_square.rs   chi-square test and curve
    └── stegno-gui/         desktop app (egui / eframe)
        └── src/
            ├── main.rs         opens the window
            ├── app.rs          app state and tab bar
            ├── theme.rs        colours and spacings
            ├── widgets.rs      building blocks shared by the tabs
            ├── worker.rs       calculations in the background
            ├── tab_hide.rs
            ├── tab_reveal.rs
            └── tab_analysis.rs
```

The GUI only calls functions from `stegno-core`. All calculations
live in the core, so they can be tested without a window.

## Build and run

Requirements: Rust 1.95 or newer (install with [rustup](https://rustup.rs)),
and a C linker (Linux: `gcc`, Windows: Visual Studio Build Tools).

```sh
cargo run -p stegno-gui              # start the app
cargo run -p stegno-gui --release    # optimized, use for large images
cargo test --locked                  # run all tests
cargo build --release                # build, result in target/release/
```

## Technology

Rust with egui / eframe. Versions in `Cargo.toml` are pinned with `=` and are
not updated until the project is handed in.

| Purpose | Crate |
|---|---|
| User interface | `eframe` / `egui` |
| Plots | `egui_plot` |
| File dialogs | `rfd` |
| Loading / saving images | `image` |
| Encryption | `aes-gcm` |
| Key derivation | `argon2` |
| Random salt and nonce | `getrandom` |
| Pseudo-random order (scatter) | `rand_chacha` |
| Chi-square distribution function | `statrs` |

LSB embedding, PSNR/MSE and the chi-square sum are our own code. AES is never
implemented by hand.

## Sources

- Cheddad, A. (2009). *Steganoflage: A New Image Steganography Algorithm.*
  Dissertation, University of Ulster. (LSB, image formats, PSNR/MSE)
- Westfeld, A. & Pfitzmann, A. (2000). *Attacks on Steganographic Systems.*
  LNCS 1768. (visual attack, chi-square attack)
- NIST (2023). *FIPS 197: Advanced Encryption Standard.*
- BSI (2026). *TR-02102-1: Cryptographic Mechanisms, version 2026-01.*
  (GCM, Argon2id, IV and tag length)
- Provos, N. & Honeyman, P. (2003). *Hide and Seek: An Introduction to
  Steganography.* IEEE Security & Privacy. (terms: capacity, security, robustness)
