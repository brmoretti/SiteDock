# SiteDock

SiteDock is a Linux desktop app based on Linux Mint Web App Manager, built with GTK4 and Rust.

## Install (no compile for end users)

1. Open the project **Releases** page.
2. Download the `.deb` file for your architecture.
3. Install:

```bash
sudo apt update
sudo apt install ./sitedock_<version>_<arch>.deb
```

Then launch **SiteDock** from the app menu.

## Build .deb locally (maintainers)

```bash
sudo apt update
sudo apt install -y build-essential pkg-config libgtk-4-dev dpkg-dev curl

curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

cd <project-folder>
./scripts/build-deb.sh
```

Output:

- `dist/sitedock_<version>_<arch>.deb`

## Uninstall

If installed from `.deb`:

```bash
sudo apt remove sitedock
```

If installed with local user script:

```bash
cd <project-folder>
./scripts/uninstall.sh
```

## License

GPL-3.0-or-later.
