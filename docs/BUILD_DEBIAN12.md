# Build Mora Browser on Debian 12

These instructions target Debian 12 (Bookworm), x86_64, and a desktop such as XFCE.

## Install system dependencies

~~~bash
sudo apt update
sudo apt install -y build-essential curl file libayatana-appindicator3-dev librsvg2-dev libssl-dev libwebkit2gtk-4.1-dev libxdo-dev pkg-config
~~~

WebKitGTK is the Linux web-rendering dependency planned for Tauri's WebView. It renders website content; it is not a Rust browser engine.

## Install Rust

~~~bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
rustup toolchain install stable
rustup default stable
rustup component add rustfmt clippy
~~~

## Clone and check

~~~bash
git clone https://github.com/mirkov888/MoraBrowser.git
cd MoraBrowser
cargo fmt --manifest-path src-tauri/Cargo.toml --all -- --check
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
~~~

## Run the desktop shell

~~~bash
cargo install tauri-cli --version '^2' --locked
cd src-tauri
cargo tauri dev
~~~

The current milestone is the desktop shell and Rust command bridge. Website rendering, real navigation, tabs, downloads, and privacy features are not implemented.

## Troubleshooting

- If GTK/WebKitGTK development packages are missing, install the packages above and retry.
- Check WebKitGTK with: pkg-config --modversion webkit2gtk-4.1
- A desktop display server is required to launch the GUI. CI checks compilation and tests, not interactive GUI behavior.
