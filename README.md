# SiteDock (Web Apps for Linux)

SiteDock is a Linux desktop app based on Linux Mint Web App Manager, built with GTK4 and Rust.

## Suggested app name

Suggested product name: **SiteDock**

Reason: short, easy to remember, and clearly communicates websites docked as apps.

## Install (no compile for end users)

1. Open the project **Releases** page.
2. Download the `.deb` file for your architecture.
3. Install:

```bash
sudo apt update
sudo apt install ./webapp-manager-rs_<version>_<arch>.deb
```

Then launch from the app menu.

## Build .deb locally (maintainers)

```bash
sudo apt update
sudo apt install -y build-essential pkg-config libgtk-4-dev dpkg-dev curl

curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

cd webapp-manager-rs
./scripts/build-deb.sh
```

Output:

- `dist/webapp-manager-rs_<version>_<arch>.deb`

## Uninstall

If installed from `.deb`:

```bash
sudo apt remove webapp-manager-rs
```

If installed with local user script:

```bash
cd webapp-manager-rs
./scripts/uninstall.sh
```

## License

GPL-3.0-or-later.
