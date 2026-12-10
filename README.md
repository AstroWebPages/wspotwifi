```markdown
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

```

2. Run the universal installer:
```bash
chmod +x install.sh
./install.sh

```



## Usage

### Start the Radar

* **On Linux PC:**
```bash
sudo wspotwifi

```


* **On Android (Termux):**
```bash
wspotwifi

```



### Example Output

```text
=============================================================================
  WSPOTWIFI | wlan0 | cmd_wifi (38 ms) | Scan #14
  Press [q], [Esc] or [Ctrl+C] to exit | Real-time Wi-Fi Signal Leaderboard
=============================================================================
#   SSID                 dBm      QUALITY      TREND  AGE    BAND    BSSID
-----------------------------------------------------------------------------
1   Home_Fiber_5G         -48 dBm [##########] +3     0.4s     5G:36   AA:BB:CC:11:22:33
2   Home_Fiber_2.4G       -54 dBm [#########-] +1     0.4s   2.4G:6    AA:BB:CC:11:22:34
3   Office_Mesh_Ext       -67 dBm [######----] -2     0.8s     5G:149  DD:EE:FF:44:55:66
4   Neighbor_Net          -81 dBm [###-------]   =    1.1s   2.4G:11   11:22:33:77:88:99
-----------------------------------------------------------------------------
  BEST SPOT NOW: Home_Fiber_5G (-48 dBm | 100%)

```

### Column Guide & Controls

* **`dBm` & `QUALITY`:** Signal strength from `-100 dBm` (`0%`) to `-50 dBm` or stronger (`100%`). Row `#1` is highlighted in green as your current strongest access point.
* **`TREND`:** Signal delta compared to the previous scan (`+N` = getting closer, `-N` = moving away, `=` = stable, `NEW` = newly discovered AP).
* **`AGE`:** Freshness of the scan reading reported by the driver/framework.
* **`BAND`:** Frequency band (`2.4G`, `5G`, or `6G`) and channel number.
* **Controls:** Press **`q`**, **`Esc`**, or **`Ctrl+C`** at any time to exit cleanly and restore terminal cursor state.

### Launching Remotely via ADB (Android)

You can trigger `wspotwifi` on your Android screen from a PC over ADB:

```bash
adb shell "su -c am startservice --user 0 -n com.termux/com.termux.app.RunCommandService -a com.termux.RUN_COMMAND --es com.termux.RUN_COMMAND_PATH /data/data/com.termux/files/usr/bin/wspotwifi --ez com.termux.RUN_COMMAND_BACKGROUND false"

```

## License

MIT

```

```
