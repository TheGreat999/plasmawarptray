<div align="center">

# warp-tray

**A tiny system tray indicator for [Cloudflare WARP](https://developers.cloudflare.com/warp-client/) on Linux.**

![Rust](https://img.shields.io/badge/Rust-2021-orange?logo=rust)
![Platform](https://img.shields.io/badge/platform-Linux-blue?logo=linux)
![Desktop](https://img.shields.io/badge/KDE%20Plasma-StatusNotifierItem-1d99f3?logo=kde)
[![License: LGPL v2.1+](https://img.shields.io/badge/License-LGPL%20v2.1%2B-blue.svg)](LICENSE)

</div>

---

`warp-tray` shows whether WARP is connected and lets you connect or disconnect from your panel. It is a single small binary: no Python, no GTK, no icon-theme lookups. The icons are rendered from SVG at build time and embedded in the executable.

## Features

- **At-a-glance status.** An orange icon means connected, a grey icon means not connected.
- **Out of the way when off.** When WARP is disconnected the item is marked *Passive*, so KDE Plasma tucks it into the hidden-icons area (`^`).
- **One-click toggle.** Right-click opens a menu with a single item, **Connect** or **Disconnect**.
- **Instant refresh.** Send `SIGUSR1` to make it re-check right away, for example from a shell function.
- **Fallback polling.** Status is also re-checked every 15 s, so changes made elsewhere (boot-time reconnect, running `warp-cli` by hand, network drops) still show up.
- **Burst polling after changes.** After a toggle or signal it polls every 700 ms for 8 s, because `warp-cli connect` returns before the tunnel is actually up.
- **Single instance.** A lock file in `$XDG_RUNTIME_DIR` stops autostart and a manual launch from showing two icons.
- **Lightweight.** Single-threaded async runtime, size-optimised release profile with LTO and stripped symbols.

## Requirements

| Requirement | Notes |
|---|---|
| Linux with a D-Bus session | |
| A tray that supports **StatusNotifierItem** | KDE Plasma works out of the box. GNOME needs the *AppIndicator* extension. |
| [Cloudflare WARP client](https://developers.cloudflare.com/warp-client/get-started/linux/) | `warp-cli` must be on your `PATH`. |
| [Rust toolchain](https://rustup.rs/) **1.89+** | Needed to build. 1.89 is required for `File::try_lock`. |

## Installation

```bash
git clone https://github.com/TheGreat999/plasmawarptray.git
cd warp-tray
./install.sh
```

`install.sh` does the following:

1. Builds the release binary with `cargo build --release`.
2. Stops any running copy of `warp-tray`.
3. Installs the binary to `~/.local/bin/warp-tray`.
4. Adds an autostart entry at `~/.config/autostart/warp-tray.desktop`.

Start it now without logging out:

```bash
nohup ~/.local/bin/warp-tray >/dev/null 2>&1 &
```

> Make sure `~/.local/bin` is on your `PATH` if you want to run `warp-tray` by name.

## Usage

| Action | Result |
|---|---|
| Hover | Tooltip: `WARP: connected` or `WARP: not connected` |
| Right-click | Menu with **Connect** or **Disconnect** |
| Left-click | Nothing (on purpose) |

### Instant updates from the terminal

If you toggle WARP from a shell, tell the tray to re-check immediately:

```bash
pkill -USR1 -x warp-tray
```

[`warp-function.sh`](warp-function.sh) has a ready-made `warp` toggle function that does this for you. Add it to your `~/.bashrc`:

```bash
warp() {
    if warp-cli status | grep -qi 'Disconnected'; then
        echo "Connected"
        warp-cli connect
    else
        echo "Disconnected"
        warp-cli disconnect
    fi
    pkill -USR1 -x warp-tray 2>/dev/null
    return 0
}
```

## Customising the icons

The tray icons live in [`icons/`](icons/):

- `icons/warp-tray-connected.svg`
- `icons/warp-tray-disconnected.svg`

[`build.rs`](build.rs) renders both SVGs at 16, 22, 24, 32, 44, 48, 64, 96 and 128 px with [`resvg`](https://github.com/linebender/resvg) and embeds the pixels in the binary. To change an icon, edit the SVG and run `./install.sh` again.

## How it works

```
 warp-cli status ──► warp_connected() ──► tray state ──► StatusNotifierItem (D-Bus)
        ▲                                     │
        │                                     ▼
  poll every 15 s                     Active  + orange icon
  burst every 700 ms (8 s)            Passive + grey icon
        ▲
        │
 SIGUSR1 / menu click
```

- The tray is registered first and the real state is read afterwards, so a slow `warp-cli` (or a WARP daemon that is not up yet at login) never delays the icon.
- WARP counts as connected only when `warp-cli status` reports exactly `Connected`. `Connecting` and `Disconnected` both count as not connected.
- Menu actions run `warp-cli` on a separate thread so the D-Bus handler never blocks.

## Project structure

```
warp-tray/
├── src/main.rs           # Tray logic, polling loop, signal handling
├── build.rs              # Renders icons/*.svg into embedded ARGB pixmaps
├── icons/                # Connected / disconnected SVG icons
├── install.sh            # Build + install + autostart setup
├── warp-tray.desktop     # Autostart entry template
├── warp-function.sh      # Optional bash `warp` toggle with instant tray refresh
└── Cargo.toml
```

## Uninstall

```bash
pkill -x warp-tray
rm ~/.local/bin/warp-tray ~/.config/autostart/warp-tray.desktop
```

## Built with

- [`ksni`](https://crates.io/crates/ksni): StatusNotifierItem (KDE/freedesktop tray) implementation
- [`signal-hook`](https://crates.io/crates/signal-hook): `SIGUSR1` handling
- [`resvg`](https://crates.io/crates/resvg): build-time SVG rendering

## Contributing

This is a one-off vibe coded project, if you would like to add more feature please create an pull request but don't expect it will be merged.
You can always fork it.

## License

Copyright (C) 2026 [TheGreat999](https://github.com/TheGreat999)

Released under the [GNU Lesser General Public License v2.1 or later](LICENSE) (`LGPL-2.1-or-later`).

You are free to use, study, share and modify this software, including in commercial work. If you distribute a modified version of warp-tray itself, you must release those changes under the same license and keep the copyright notice, so credit stays with the original author.

## Disclaimer
This is a full AI generated project

This is an unofficial project and is not affiliated with or endorsed by Cloudflare. "Cloudflare" and "WARP" are trademarks of Cloudflare, Inc.
