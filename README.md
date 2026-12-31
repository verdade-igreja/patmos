# Patmos

A simple, free and open-source presentation software for live projection.

## Goal

An alternative to ProPresenter and Holyrics that is simpler, better and free. Written in Rust,
with very few features, each one stable before the next one starts.

## What it does

Patmos has two windows: the **operator** window, where a person runs the service, and the
**output** window, which shows slide text, images or video over a background, borderless and
fullscreen on a chosen monitor. Around that: a song library with lyrics, a run order, backgrounds
and templates, an auto mode that advances slides on timings, a phone remote, and OBS integration.
The interface is in Brazilian Portuguese and English. The first start follows the system (Portuguese when it is neither); Configurações ▸ Idioma changes it from the next start.

It runs on Windows, Linux and macOS. Windows has an installer (see "Download"); on Linux and macOS
you build from source.

## Build and run

Build, test and run:

```bash
cargo test --workspace
cargo run -p patmos
```

Building the video crate needs libmpv. On Linux, install `libmpv-dev` (pkg-config package `mpv`). On macOS, see "Run on macOS" below. On Windows, from a Visual Studio developer prompt, run `scripts/fetch-mpv-windows.ps1`, set `MPV_DIR` to the folder it prints, and put that folder on `PATH`.

### Run on macOS

There is no macOS download. To run from source, with the Xcode command line tools
(`xcode-select --install`), [Homebrew](https://brew.sh) and [Rust](https://rustup.rs) installed:

```bash
brew install mpv pkgconf
export PKG_CONFIG_PATH="$(brew --prefix libarchive)/lib/pkgconfig"
cargo run --release -p patmos
```

`libarchive` is keg-only in Homebrew, so without `PKG_CONFIG_PATH` the build does not find `mpv`.
Add `-- --windowed` after `patmos` on a single screen.

The output opens on monitor index 1, in winit's `available_monitors()` order. Pass
`--output-monitor <index>` to choose another. On a single screen, skip fullscreen and keep the
window decorations:

```bash
cargo run -p patmos -- --windowed
```

`--windowed-size <W>x<H>` (default `960x540`) sets that window's size. A wide output on one
screen:

```bash
cargo run -p patmos -- --windowed --windowed-size 1440x300
```

`--background <path>` loads a PNG or JPEG behind the text. A missing, unreadable or oversized file
falls back to black and the error is shown in the status line.

Keys, from either window, with no modifiers and no key repeat (F1, or Ver ▸ Atalhos, shows them
in the app). Right, Space and Page Down move to the next slide; Left and Page Up move to the
previous slide; Alt + Down and Alt + Up do the same even while typing; 1–9 go to that section; B, "."
(a slide clicker's blank button) or F3 toggles black; T or F2 hides the text; G or F4 removes the background; F5 freezes the output (or
lifts the freeze); F6 takes the announcements off the screen; F7 turns the projection on or off; F8 clears everything off the screen (Desfazer
brings it back).
T, F2, G and F4 work on a song only. A live video takes Space to play or pause, Home to restart and
Left and Right to seek 5 seconds. In the operator window Enter puts the marked slide on air,
Ctrl/Cmd + Left or Right opens the previous or next item, Ctrl/Cmd + F finds, Ctrl/Cmd + Z undoes,
Ctrl/Cmd + A selects all, Delete takes an item out of the run order and Ctrl/Cmd + Up or Down moves
it.

A section of the run order can be kept in every run order ("Keep in every run order" in its menu):
a change to it shows in all of them.

With Emet connected (Configurações → Emet), Roteiros shows its coming services under "Do Emet".
"Criar roteiro" makes a service's run order; on one already there, "Atualizar" says what will
change first. What you took out or reordered in Patmos stays as you left it.

Keys do nothing while a text field has focus, or while a dialog or a floating panel is open.
Holding a key moves one slide. The operator window lists the slides; a click puts that slide on the
output.

The phone remote, OBS, sound, the output screen and diagnostics are in the Configurações menu of
the operator window. Each one opens a floating panel; Esc closes the top panel.

## Songs

Song files, the library and the run order are the next layer on the same two windows.

```bash
cargo run -p patmos -- --data-dir /tmp/patmos --import /path/to/song-files
cargo run -p patmos -- --data-dir /tmp/patmos --windowed
```

`--import` reads every `.txt` file in that directory (not its subdirectories), prints a report and
exits. Add `--replace` to update a song that is already stored. The window then opens on the same
`--data-dir`. Without `--data-dir`, the database is `~/.local/share/patmos/patmos.db` on Linux and
`%LOCALAPPDATA%\verdade-igreja\patmos\data\patmos.db` on Windows.

`--lang en` or `--lang pt-BR` sets the interface language for that run. The operator window opens
maximized (the taskbar and menu bar stay). `--operator-size <W>x<H>` keeps that size instead
(minimum `960x510`). `--output-monitor`, `--windowed`, `--windowed-size` and `--background` are
described above.

A second Patmos on the same database prints "Patmos já está aberto" and exits 1. After a crash,
the next start reopens the same event and slide.

## Download

Windows, per user, without an administrator:

[patmos-setup.exe](https://github.com/verdade-igreja/patmos/releases/latest/download/patmos-setup.exe)

The installer puts Patmos in `%LOCALAPPDATA%\Programs\Patmos`. Uninstalling removes the program
only. The library and media stay in `%LOCALAPPDATA%\verdade-igreja\patmos\data`.

Patmos needs the GPU vendor's driver, because that driver brings `vulkan-1.dll`.

Each release also has
[SHA256SUMS.txt](https://github.com/verdade-igreja/patmos/releases/latest/download/SHA256SUMS.txt).
On Windows, from the folder where you saved the installer:

```powershell
Get-FileHash .\patmos-setup.exe -Algorithm SHA256
```

The hash must match the `patmos-setup.exe` line (the hash, two spaces, then the file name).

### Updates

Patmos looks for a newer release on GitHub when it opens, and again on Configurações >
Atualizações. The page shows the release notes. On Windows, "Baixar e instalar" downloads
`patmos-setup-X.Y.Z.exe`, checks it against `SHA256SUMS.txt` (a file that does not match is
discarded), closes Patmos, installs silently and starts it again; it asks first when something is
live. On Linux and macOS the page links to the release instead. The check at start can be turned
off on the same page, or for one launch with `--no-update-check`.

## Releasing

1. Set `[workspace.package] version` in `Cargo.toml` to `X.Y.Z`. The workspace crates use
   `version.workspace = true`, so they follow that number.
2. Tag that commit `vX.Y.Z` (the same numbers, with a `v`).
3. Push the tag. The release workflow checks the tag against the `patmos` package version, runs
   the tests, builds the executable and publishes `patmos-setup-X.Y.Z.exe`, `patmos-setup.exe`
   and `SHA256SUMS.txt`.

## Docs

- [Glossary](GLOSSARY.md)
- [Decisions](docs/adr)
- [OBS integration notes](docs/research/obs-integration.md)
- [Contributing](CONTRIBUTING.md) and [Security](SECURITY.md)

## License

GPL-3.0-or-later. See [LICENSE](LICENSE). Bundled fonts and libmpv keep their own licenses
(see `crates/patmos/assets/fonts/`, `crates/patmos-kit/src/assets/fonts/` and `installer/licenses/`).
