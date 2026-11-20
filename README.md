# Stegno

**Unnoticed encryption through image manipulation.**

Stegno hides secret text messages invisibly inside images and shows live how
much the image is changed by doing so.

Interdisciplinary project (IDPA) in computer science and mathematics at the
bwd Bern vocational baccalaureate school (IMS, class IM24A).

> **Status:** project skeleton. The crates, modules and GUI tabs exist, the
> functionality is still to be built. Every module's doc comment describes
> what belongs in it.

## The idea

- **Encryption** makes a message *unreadable*.
- **Steganography** makes a message *invisible*.
- **Stegno does both.**

1. **Encrypt (optional).** If a password is given, the message is encrypted
   with AES-256-GCM. The key is derived from the password with Argon2id.
   Without the password the message cannot be read.
2. **Hide.** The (encrypted) bits are written into the least significant
   bits (LSB) of the pixels' colour values. Changing a colour value by 1 out
   of 255 is invisible to the eye.
3. **Reveal.** The receiver opens the image, enters the password and gets the
   message back.

Following Westfeld & Pfitzmann, the message should be encrypted before
embedding: encrypted data looks statistically like random noise, so it is
harder to detect. This links cryptography and steganography in this project.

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
  original) probably contains hidden data. Shown as a curve of the embedding
  probability over the analysed part of the image.
- **Experiment mode:** measurement series over many images, fill levels,
  strengths and embedding modes, exported as CSV.

## Features

**Hide**
- Load PNG, BMP or JPEG (file dialog or drag & drop); output is always PNG.
- Text message (UTF-8, umlauts and emojis) and optional password.
- Strength slider: 1 to 4 bits per colour channel.
- Live capacity: "X of Y characters free".
- Embedding mode: sequential or distributed (positions derived from the
  password, so only available with a password).
- Live preview: original, stego image, bit plane, amplified difference image.

**Reveal**
- Strength and mode are read from the header, the user only enters the password.
- Wrong password or no message gives a clear error, never a crash.

**Analysis**
- PSNR and MSE, visual attack, chi-square attack with plot.

**Experiment**
- Random messages at 0, 10, 25, 50, 75 and 100 % of the capacity,
  sequential and distributed, 1 to 4 bits per channel.
- PSNR, MSE and chi-square for each combination, CSV export, fixed seed.

**Not a goal:** protection against modern machine-learning detection,
surviving recompression (WhatsApp, Instagram, ...), user accounts or servers.
Stegno works fully offline and never stores or logs passwords.

## How the data is stored

```text
[magic "STG1" 4][version 1][mode 1][bits per channel 1][encrypted 1]
[salt 16][nonce 12][payload length 4][payload n]          (sizes in bytes)
```

- The 40-byte header is always written sequentially with 1 bit per channel
  value, so the receiver can read the settings before anything else.
- The payload uses the remaining channel values with k bits each, either
  sequentially or in a pseudo-random order (distributed).
- Capacity: `N = width * height * 3 - 320` free channel values,
  maximum message = `floor(N * k / 8) - 16` bytes (`- 16` only when encrypted).
- Only lossless formats keep the hidden bits. JPEG compression destroys them,
  therefore the result is always saved as PNG.

## Project structure

```text
stegno/
├── Cargo.toml              workspace
└── crates/
    ├── stegno-core/        library: all logic, no user interface, tested with cargo test
    │   └── src/
    │       ├── lib.rs
    │       ├── error.rs        StegnoError, readable error messages
    │       ├── lsb.rs          embed / extract, k bits, sequential / distributed
    │       ├── crypto.rs       Argon2id + AES-256-GCM
    │       ├── format.rs       header, capacity
    │       ├── analysis.rs     PSNR, MSE, bit plane, difference image
    │       ├── chi_square.rs   chi-square attack and curve
    │       └── experiment.rs   measurement series, CSV
    ├── stegno-gui/         desktop app (egui / eframe)
    │   └── src/
    │       ├── main.rs         opens the window
    │       ├── app.rs          app state and tab bar
    │       ├── tab_hide.rs
    │       ├── tab_reveal.rs
    │       ├── tab_analysis.rs
    │       └── tab_experiment.rs
    └── stegno-cli/         command line tool (hide, reveal, analyze, experiment)
```

The GUI and the CLI only call functions from `stegno-core`. All calculations
live in the core, so they can be tested without a window.

## Build and run

Requirements: Rust 1.85 or newer (install with [rustup](https://rustup.rs)),
and a C linker (Linux: `gcc`, Windows: Visual Studio Build Tools).

```sh
cargo run -p stegno-gui              # start the app
cargo run -p stegno-gui --release    # optimized, use for large images
cargo run -p stegno-cli              # command line tool
cargo test                           # run all tests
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
| Permutation (distributed mode) | `rand`, `rand_chacha` |
| Chi-square distribution function | `statrs` |
| CSV export | `csv` |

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
