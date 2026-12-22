# Zellij Status Bar Next-Generation

[![Lint](https://github.com/fulldecent/zellij-status-bar-ng/actions/workflows/lint.yml/badge.svg)](https://github.com/fulldecent/zellij-status-bar-ng/actions/workflows/lint.yml) [![Build and test](https://github.com/fulldecent/zellij-status-bar-ng/actions/workflows/build-test.yml/badge.svg)](https://github.com/fulldecent/zellij-status-bar-ng/actions/workflows/build-test.yml)

A drop-in replacement for Zellij’s default `status-bar` plugin. We follow the active Zellij theme, and our goal is to become the default status bar.

Zellij Status Bar Next-Generation offers:

* GNU nano-style key hints (instead of chevron / powerline pills)
* Fully responsive across all terminal widths
* Click-to-activate any shortcut
* A nested or ascended session dims the row, as the stock status bar does

![This status bar at 80 columns](screenshot.svg)

This is a [Zellij](https://zellij.dev/) plugin and supports Zellij 0.46 or newer.

## Upstream

This plugin compiles against `zellij-tile` 0.46.1. The stock status bar it follows is Zellij 0.46.1, commit [`af1cb35679f933382fd846325babe1a080508c5c`](https://github.com/zellij-org/zellij/commit/af1cb35679f933382fd846325babe1a080508c5c), at [`default-plugins/bars`](https://github.com/zellij-org/zellij/tree/v0.46.1/default-plugins/bars/src/status_bar). Current released Zellij is 0.46.1. Unreleased `main` is [`d4dbd0aa3d5de689b466cd35e05f78411162cee0`](https://github.com/zellij-org/zellij/commit/d4dbd0aa3d5de689b466cd35e05f78411162cee0).

## Try it out

1. Select the latest wasm release and install to your plugins folder:

   ```sh
   name="com.github.fulldecent.zellij-status-bar-ng.wasm"
   base="https://github.com/fulldecent/zellij-status-bar-ng/releases/latest/download"
   mkdir -p ~/.config/zellij/plugins
   curl -fL -o ~/.config/zellij/plugins/"$name" "$base/$name"
   curl -fL -o ~/.config/zellij/plugins/"${name}.sigstore.jsonl" "$base/${name}.sigstore.jsonl"
   ```

   If you have the `gh` command, verify the file build attestation:

   ```sh
   gh attestation verify ~/.config/zellij/plugins/"$name" \
     -R fulldecent/zellij-status-bar-ng \
     --bundle ~/.config/zellij/plugins/"${name}.sigstore.jsonl"
   ```

2. Start a new session (or tab if already in Zellij):

   ```sh
   zellij --layout-string 'layout {
       pane size=1 borderless=true {
           plugin location="tab-bar"
       }
       pane
       pane size=1 borderless=true {
           plugin location="file:~/.config/zellij/plugins/com.github.fulldecent.zellij-status-bar-ng.wasm"
       }
   }'
   ```

   Grant `ReadApplicationState`, `ChangeApplicationState`, and `RunActionsAsUser` when Zellij asks. Click that row and press `y`.

3. Try accessing the session menu (`^O`) and notice how the status bar updates. Also try clicking buttons there.

## Installation

Use [Try it out](#try-it-out) to download the plugin (this also confirms permissions).

Open your `~/.config/zellij/config.kdl` and replace the existing `status-bar` line with:

```kdl
status-bar location="file:~/.config/zellij/plugins/com.github.fulldecent.zellij-status-bar-ng.wasm"
```

Quit and reopen Zellij to load your new status bar!

If you already have `layouts/default.kdl`, keep `plugin location="status-bar"` on the bottom row.

To upgrade: repeat [Try it out](#try-it-out) > step 1, then start a new session.

## Usage

In Normal mode the bottom line shows chips such as `^G Lock` and `Alt + ⌥N New Pane`, with no ``. `Ctrl +` is bold. The chip is the theme’s dark ribbon color on the ribbon gray, and the label is that gray on the bar.

When a mode such as Tab or Session is active, that name sits at the far left, before `Ctrl +`, so the shortcuts read as that mode’s commands. Those in-mode keys are unmodified (`L Layout Manager`), with no `^` caret.

Session mode, 160 columns:

![Session mode at 160 columns](shots/session.svg)

Tab mode, 160 columns:

![Tab mode at 160 columns](shots/tab.svg)

Click a chip to run that action. Hover reverses a labeled chip, the key and the name together, including the space on each side. A key with no name is reversed, and it turns normal on hover. A combo such as `⌥←↓↑→` highlights and clicks one arrow. A chip such as `^N Resize` is eleven cells, all one target.

Mouse over `^N Resize`, 80 columns:

![Mouse over Resize at 80 columns](shots/hover.svg)

Mouse over `↓` in `⌥←↓↑→`, 160 columns, two panes:

![Mouse over the down arrow at 160 columns](shots/hover-focus.svg)

### GNU nano display of shortcuts

The current Zellij status bar uses an angle-bracket glyph between keyboard shortcuts. We believe this is incorrect because in other UIs, this glyph is associated with breadcrumbs and denoting a parent-child relationship between the left and right item. The GNU nano approach is more succinct, and its metaphor is familiar for showing keyboard shortcuts.

80 columns:

![This status bar at 80 columns](screenshot.svg)

### Responsive display

A wide terminal keeps labels. A narrow one shortens names, then drops names from the right, then drops keys from the right with `...`, and only then a colored `...`. The visible width never exceeds the screen.

20 columns:

![This status bar at 20 columns](shots/w20.svg)

40 columns:

![This status bar at 40 columns](shots/w40.svg)

100 columns:

![This status bar at 100 columns](shots/w100.svg)

Widths 1 through 100 are covered by `tests/widths.rs`. The pictures are SVG from [Zellij Plugin Snapshot](https://github.com/fulldecent/zellij-plugin-snapshot). Session mode, Tab mode, and mouse-over pictures are in the [gallery](README-RESPONSIVE-GALLERY.md).

### Uninstall

Edit your `~/.config/zellij/config.kdl` again and replace the `status-bar` line with:

```kdl
status-bar location="zellij:status-bar"
```

## Development

Thank you for taking an interest in improving Zellij Status Bar Next-Generation.

You will need Git, your platform's native build tools and the Rust tooling described in [rust-toolchain.toml](rust-toolchain.toml). We recommend rustup to manage your rust tooling, but install it using your system package manager rather than the dangerous methods on the rustup website ([ref](#references)).

### Linux

On Ubuntu 22.04+ or Debian 12+:

```sh
sudo apt update
sudo apt install git build-essential rustup
```

On Fedora:

```sh
sudo dnf install git gcc rustup
```

If your distribution has no `rustup` package, follow [other rustup installation methods](https://rust-lang.github.io/rustup/installation/other.html).

### macOS

```sh
xcode-select --install
brew install git rustup
```

Homebrew's `rust` formula is a standalone compiler. It does not honor `rust-toolchain.toml`. Use `rustup` instead.

### Windows

```powershell
winget install --exact --id Git.Git
winget install --exact --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install --exact --id Rustlang.Rustup
```

Clone the project and build. On Linux and macOS:

> [!NOTE]
> If you do not require cross compilation, remove the `DYLD_LIBRARY_PATH="..."` part of all commands in this README.

```sh
git clone https://github.com/fulldecent/zellij-status-bar-ng.git
cd zellij-status-bar-ng
rustup show
cargo_bin=$(rustup which cargo)
export PATH="$(dirname "$cargo_bin"):$PATH"
export DYLD_LIBRARY_PATH="$(cd "$(dirname "$cargo_bin")/../lib" && pwd)" # macOS only; omit on Linux
cargo check --locked
cargo build --locked
```

In PowerShell:

```powershell
git clone https://github.com/fulldecent/zellij-status-bar-ng.git
Set-Location zellij-status-bar-ng
rustup show
$cargo = rustup which cargo
if (-not $cargo) { exit 1 }
$bin = Split-Path $cargo
$env:PATH = "$bin;$env:PATH"
cargo check --locked
cargo build --locked
```

Run this directly with:

```sh
zellij --layout layout/dev.kdl
```

### Testing

```sh
rustup show
cargo_bin=$(rustup which cargo)
export PATH="$(dirname "$cargo_bin"):$PATH"
export DYLD_LIBRARY_PATH="$(cd "$(dirname "$cargo_bin")/../lib" && pwd)" # macOS only; omit on Linux
cargo test --locked --target "$(rustc -vV | sed -n 's/^host: //p')"
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

`cargo test` runs the Rust tests in `src/` and `tests/widths.rs`. The target in [.cargo/config.toml](.cargo/config.toml) is `wasm32-wasip1`, and that wasm cannot run these tests. [tests/snapshot.sh](tests/snapshot.sh) builds the release wasm, runs every script in [shots/](shots/), and exits non-zero unless those bytes match the committed `shots/*.ansi.txt` files. SVG is traced. `diff` does not compare it. The 80-column picture is committed as [screenshot.svg](screenshot.svg) at the repository root. The other pictures are committed beside their YAML scripts.

```sh
rustup show
cargo_bin=$(rustup which cargo)
export PATH="$(dirname "$cargo_bin"):$PATH"
export DYLD_LIBRARY_PATH="$(cd "$(dirname "$cargo_bin")/../lib" && pwd)" # macOS only; omit on Linux
cargo install zellij-plugin-snapshot --version 0.2.2 --locked
sh tests/snapshot.sh
```

In PowerShell:

```powershell
rustup show
$cargo = rustup which cargo
if (-not $cargo) { exit 1 }
$bin = Split-Path $cargo
$env:PATH = "$bin;$env:PATH"
$hostTriple = (rustc -vV | Select-String '^host: ').Line.Split(' ')[1]
cargo test --locked --target $hostTriple
cargo fmt --all -- --check
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

```sh
npx prettier@latest --check . --write
npx markdownlint-cli@latest "**/*.md" --fix
```

### Releases

Use `fix:`, `feat:` or `BREAKING CHANGE:` in your commit messages. When you push commits to `main`, the release workflow will create a pull request which bumps the version and kicks off a release when you merge.

The released binary is named `com.github.fulldecent.zellij-status-bar-ng.wasm`.

### Maintenance

The project administrator completes these maintenance tasks each month.

1. Identify external Actions in [.github/workflows](./.github/workflows) and update them when it is safe.
1. Review the Rust toolchain in `rust-toolchain.toml`.
1. Review [zellij-plugin-snapshot](https://github.com/fulldecent/zellij-plugin-snapshot) releases. Update every `cargo install zellij-plugin-snapshot --version` line. Regenerate each `shots/*.ansi.txt` and its SVG when the host output changes. Commit [screenshot.svg](screenshot.svg) at the repository root. Commit the other SVG files beside their YAML scripts.

## Project scope

This status bar is intended to replace the built-in Zellij status bar ([`default-plugins/bars` at v0.46.1](https://github.com/zellij-org/zellij/tree/v0.46.1/default-plugins/bars/src/status_bar)). In this interest, we limit this project only to the following features which we consider to be the highest priority.

* GNU nano display of shortcuts
* Responsive display that never exceeds the screen
* Theme colors from the active Zellij session

Out of scope:

* No separate color scheme
* No format-string language or extra widgets
* It does not replace the tab bar
* Layouts do not point at an HTTPS plugin URL

## References

1. We use "Title Case" only for proper nouns, this includes the name of our project.
1. We use a workaround so that rustup works without replacing your system Rust programs ([issue](https://github.com/rust-lang/rustup/issues/5025#issuecomment-6869331794)).
1. This project is built based on [best practices documented in zellij-plugin-template](https://github.com/fulldecent/zellij-plugin-template), release v0.5.0.
1. This project is built based on [best practices documented in rust-template](https://github.com/fulldecent/rust-template/), release v1.1.1.
1. This project is built based on [best practices documented in project-template](https://github.com/fulldecent/project-template), release v1.4.1.
1. Zellij offers another installation method that points your layout configuration to an HTTPS URL. We consider that feature wrong and deprecated.
1. We speak of the official rustup installation recommendation as ugly. [Reported upstream](https://github.com/rust-lang/rust/issues/163468).
1. Render snapshots follow [Zellij Plugin Snapshot](https://github.com/fulldecent/zellij-plugin-snapshot) 0.2.2.
1. The stock comparison renderer follows [Zellij’s `default-plugins/bars` status bar](https://github.com/zellij-org/zellij/tree/v0.46.1/default-plugins/bars/src/status_bar) at tag `v0.46.1` (MIT); only the normal-mode key ribbon behavior is ported.
1. This project is released under the [MIT license](./LICENSE.md).
