# wspotwifi

A lightweight, zero-dependency Rust CLI tool for **Linux PCs** and **rooted Android devices (Termux)** that displays a real-time Wi-Fi signal leaderboard (`dBm`, signal quality bar, trend delta, band, channel, and BSSID) to help you physically locate the strongest Wi-Fi reception spot.

## Features

- **Cross-Platform Auto-Detection:** Automatically detects wireless interfaces (`wlan0`, `wlp*`, `wlo*`) and selects the fastest available backend (`wpa_cli`, `iw`, or `nmcli` on Linux PC; `cmd wifi` or `wpa_cli` on Android/Termux).
- **Real-Time Signal Leaderboard:** Ranks nearby access points from strongest to weakest RSSI (`dBm`) every ~0.8 seconds.
- **Live Movement Trend (`TREND`):** Compares current RSSI against the previous scan (`+3`, `-2`, `=`, `NEW`) to show immediately whether you are moving closer to or farther from a router.
- **BSSID-Level Tracking:** Distinguishes between multiple repeaters or mesh nodes sharing the same SSID.
- **Non-Blocking Background Scan:** Dispatches hardware scan triggers asynchronously on a separate thread so the terminal UI never freezes.
- **Zero External Crates:** Pure Rust standard library (`std`), fast compilation, and tiny binary size (~350 KB stripped).

## Requirements

### Linux PC
- Any standard Linux distribution (Debian, Ubuntu, Arch, Fedora, Kali, Alpine, etc.)
- `root` / `sudo` privileges
- At least one standard wireless utility installed (`wpa_cli`, `iw`, or `nmcli`)
- Rust toolchain (`cargo`) to build from source

### Android (Termux)
- Rooted Android device (Magisk / KernelSU)
- [Termux](https://f-droid.org/packages/com.termux/) with Rust (`pkg install rust`)
- Wi-Fi turned ON in Android Settings (active connection not required)

## Installation

1. Clone the repository:
   ```bash
   git clone [https://github.com/TU_USUARIO/wspotwifi.git](https://github.com/TU_USUARIO/wspotwifi.git)
   cd wspotwifi


   Usage
On Linux PC:

Bash
sudo wspotwifi
On Android (Termux):

Bash
wspotwifi
Press q, Esc, or Ctrl+C at any time to exit cleanly and restore terminal cursor state.
