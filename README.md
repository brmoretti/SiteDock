# Web Apps (Rust)

Linux desktop app manager based on Linux Mint Web App Manager, implemented with GTK4 and Rust.

## Install for end users (no compile)

Download the `.deb` package from the **Releases** page, then install:

```bash
sudo apt update
sudo apt install ./webapp-manager-rs_<version>_<arch>.deb
```

After install, launch from the app menu as **Web Apps (Rust)**.

## Automatic .deb builds with GitHub Actions

This project includes a release workflow:

- [.github/workflows/release-deb.yml](/home/bmoretti/Projects/webapps/webapp-manager-rs/.github/workflows/release-deb.yml)

How it works:

- Push a tag like `v0.1.0`
- GitHub Actions builds `dist/webapp-manager-rs_<version>_<arch>.deb`
- The `.deb` is attached automatically to the GitHub Release

### Create a release tag

```bash
git tag v0.1.0
git push origin v0.1.0
```

## Build a .deb package locally (maintainers)

```bash
sudo apt update
sudo apt install -y build-essential pkg-config libgtk-4-dev dpkg-dev curl

curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

cd webapp-manager-rs
./scripts/build-deb.sh
```

Output package:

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

This project is distributed under **GPL-3.0-or-later**.

Because it is based on Linux Mint Web App Manager (GPL-licensed), using MIT for this derived project is generally not appropriate.

## Notes

- Wayland compatible (GTK4).
- Does not modify the `webapp-manager/` reference directory.
