use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
struct WifiNetwork {
    bssid: String,
    ssid: String,
    rssi: i32,
    freq: u32,
    age: String,
}

fn is_android() -> bool {
    Path::new("/system/bin/app_process").exists()
        || Path::new("/data/data/com.termux").exists()
}

fn check_root() {
    let is_root = Command::new("id")
        .arg("-u")
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "0")
        .unwrap_or(false);

    if !is_root {
        eprintln!("[!] Error: wspotwifi requires root privileges.");
        if is_android() {
            eprintln!("[i] Run 'su' first in Termux, or use the wrapper installed by install.sh.");
        } else {
            eprintln!("[i] Run with 'sudo wspotwifi'.");
        }
        std::process::exit(1);
    }
}

fn run_sh(cmd: &str) -> Result<String, String> {
    let shell = if Path::new("/system/bin/sh").exists() {
        "/system/bin/sh"
    } else {
        "sh"
    };

    let output = Command::new(shell)
        .args(["-c", cmd])
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    } else {
        let err = String::from_utf8_lossy(&output.stderr).to_string();
        Err(err.lines().next().unwrap_or("Execution error").to_string())
    }
}

fn detect_iface() -> String {
    // 1. Buscar en /sys/class/net cualquier interfaz con carpeta wireless
    if let Ok(entries) = std::fs::read_dir("/sys/class/net") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if entry.path().join("wireless").exists() || name.starts_with("wl") {
                return name;
            }
        }
    }
    // 2. Respaldo con iw dev
    if let Ok(out) = run_sh("iw dev 2>/dev/null | awk '/Interface/{print $2; exit}'") {
        let iface = out.trim().to_string();
        if !iface.is_empty() {
            return iface;
        }
    }
    "wlan0".to_string()
}

fn rssi_to_percent(rssi: i32) -> u8 {
    if rssi <= -100 {
        0
    } else if rssi >= -50 {
        100
    } else {
        (2 * (rssi + 100)) as u8
    }
}

fn dbm_to_percent_from_quality(pct: i32) -> i32 {
    // Aproximacion inversa estandar de calidad % (0-100) a dBm (-100 a -50)
    let clamped = pct.clamp(0, 100);
    (clamped / 2) - 100
}

fn freq_to_band_channel(freq: u32) -> (String, u32) {
    if (2412..=2484).contains(&freq) {
        let ch = if freq == 2484 { 14 } else { (freq - 2407) / 5 };
        ("2.4G".to_string(), ch)
    } else if (5170..=5825).contains(&freq) {
        let ch = (freq - 5000) / 5;
        ("5G".to_string(), ch)
    } else if (5955..=7115).contains(&freq) {
        let ch = (freq - 5950) / 5;
        ("6G".to_string(), ch)
    } else {
        ("UNK".to_string(), 0)
    }
}

fn channel_to_freq(ch: u32) -> u32 {
    if ch == 14 {
        2484
    } else if (1..=13).contains(&ch) {
        2407 + ch * 5
    } else if (32..=177).contains(&ch) {
        5000 + ch * 5
    } else {
        0
    }
}

fn make_bar(percent: u8) -> String {
    let filled = (percent as usize) / 10;
    let empty = 10 - filled;
    format!("[{}{}]", "#".repeat(filled), "-".repeat(empty))
}

// --- BACKEND 1: Android Framework (cmd wifi) ---
fn scan_android_cmd_wifi() -> Option<Vec<WifiNetwork>> {
    let stdout = run_sh("cmd wifi list-scan-results 2>/dev/null").ok()?;
    let mut nets = Vec::new();

    for line in stdout.lines().skip(1) {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() >= 4 && cols[0].matches(':').count() == 5 {
            let bssid = cols[0].to_uppercase();
            let freq = cols[1].parse::<u32>().unwrap_or(0);
            let rssi = cols[2].parse::<i32>().unwrap_or(-100);
            let age = cols[3].to_string();
            let ssid_joined = if cols.len() >= 5 {
                cols[4..].join(" ")
            } else {
                String::new()
            };
            let ssid = if ssid_joined.is_empty() {
                "<Hidden>".to_string()
            } else {
                ssid_joined
            };
            nets.push(WifiNetwork {
                bssid,
                ssid,
                rssi,
                freq,
                age,
            });
        }
    }

    if nets.is_empty() { None } else { Some(nets) }
}

// --- BACKEND 2: wpa_cli (Linux PC & Android) ---
fn scan_wpa_cli(iface: &str) -> Option<Vec<WifiNetwork>> {
    let cmds = [
        format!("wpa_cli -i {} scan_results 2>/dev/null", iface),
        format!(
            "wpa_cli -p /data/vendor/wifi/wpa/sockets -i {} scan_results 2>/dev/null",
            iface
        ),
        format!("wpa_cli -g @android:wpa_{} scan_results 2>/dev/null", iface),
    ];

    for cmd in &cmds {
        let Ok(stdout) = run_sh(cmd) else { continue };
        let mut nets = Vec::new();

        for line in stdout.lines().skip(1) {
            let parts: Vec<&str> = line.split('\t').collect();
            if parts.len() >= 5 {
                let bssid = parts[0].trim().to_uppercase();
                let freq = parts[1].trim().parse::<u32>().unwrap_or(0);
                let rssi = parts[2].trim().parse::<i32>().unwrap_or(-100);
                let ssid = if parts[4].trim().is_empty() {
                    "<Hidden>".to_string()
                } else {
                    parts[4].trim().to_string()
                };
                nets.push(WifiNetwork {
                    bssid,
                    ssid,
                    rssi,
                    freq,
                    age: "live".to_string(),
                });
            }
        }
        if !nets.is_empty() {
            return Some(nets);
        }
    }
    None
}

// --- BACKEND 3: Linux NetworkManager (nmcli) ---
fn scan_linux_nmcli(iface: &str) -> Option<Vec<WifiNetwork>> {
    let cmd = format!(
        "nmcli -t -e no -f BSSID,CHAN,SIGNAL,SSID dev wifi list ifname {} --rescan no 2>/dev/null",
        iface
    );
    let stdout = run_sh(&cmd).ok()?;
    let mut nets = Vec::new();

    for line in stdout.lines() {
        // BSSID tiene 5 dos puntos (17 chars): AA:BB:CC:DD:EE:FF:CHAN:SIGNAL:SSID
        if line.len() < 20 {
            continue;
        }
        let bssid = line[..17].to_uppercase();
        if bssid.matches(':').count() != 5 {
            continue;
        }
        let rest = &line[18..];
        let mut parts = rest.splitn(3, ':');
        let chan = parts.next().unwrap_or("0").parse::<u32>().unwrap_or(0);
        let sig_pct = parts.next().unwrap_or("0").parse::<i32>().unwrap_or(0);
        let raw_ssid = parts.next().unwrap_or("").trim();

        let ssid = if raw_ssid.is_empty() {
            "<Hidden>".to_string()
        } else {
            raw_ssid.to_string()
        };

        nets.push(WifiNetwork {
            bssid,
            ssid,
            rssi: dbm_to_percent_from_quality(sig_pct),
            freq: channel_to_freq(chan),
            age: "nm".to_string(),
        });
    }

    if nets.is_empty() { None } else { Some(nets) }
}

// --- BACKEND 4: Linux Kernel nl80211 (iw) ---
fn scan_linux_iw(iface: &str) -> Option<Vec<WifiNetwork>> {
    let stdout = match run_sh(&format!("iw dev {} scan dump 2>/dev/null", iface)) {
        Ok(out) if !out.trim().is_empty() => out,
        _ => run_sh(&format!("iw dev {} scan 2>/dev/null", iface)).ok()?,
    };

    let mut nets = Vec::new();
    let mut cur_bssid = String::new();
    let mut cur_ssid = String::from("<Hidden>");
    let mut cur_rssi = -100;
    let mut cur_freq = 0;

    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("BSS ") && trimmed.contains("(on ") {
            if !cur_bssid.is_empty() {
                nets.push(WifiNetwork {
                    bssid: cur_bssid.clone(),
                    ssid: cur_ssid.clone(),
                    rssi: cur_rssi,
                    freq: cur_freq,
                    age: "iw".to_string(),
                });
            }
            cur_bssid = trimmed
                .strip_prefix("BSS ")
                .and_then(|s| s.split('(').next())
                .unwrap_or("")
                .trim()
                .to_uppercase();
            cur_ssid = String::from("<Hidden>");
            cur_rssi = -100;
            cur_freq = 0;
        } else if let Some(f) = trimmed.strip_prefix("freq: ") {
            cur_freq = f.trim().parse::<u32>().unwrap_or(0);
        } else if let Some(s) = trimmed.strip_prefix("signal: ") {
            if let Some(val) = s.split_whitespace().next() {
                cur_rssi = val.parse::<f32>().unwrap_or(-100.0) as i32;
            }
        } else if let Some(id) = trimmed.strip_prefix("SSID: ") {
            if !id.trim().is_empty() {
                cur_ssid = id.trim().to_string();
            }
        }
    }

    if !cur_bssid.is_empty() {
        nets.push(WifiNetwork {
            bssid: cur_bssid,
            ssid: cur_ssid,
            rssi: cur_rssi,
            freq: cur_freq,
            age: "iw".to_string(),
        });
    }

    if nets.is_empty() { None } else { Some(nets) }
}

fn main() {
    check_root();

    let running = Arc::new(AtomicBool::new(true));
    let r_key = running.clone();
    let r_scan = running.clone();

    let iface = detect_iface();
    let iface_bg = iface.clone();
    let android_env = is_android();

    let _ = Command::new("stty").args(["-icanon", "-echo"]).status();

    // Hilo 1: Escucha teclado para salida limpia
    thread::spawn(move || {
        let mut stdin = io::stdin();
        let mut buf = [0u8; 1];
        while r_key.load(Ordering::Relaxed) {
            if stdin.read(&mut buf).unwrap_or(0) > 0 {
                if matches!(buf[0], b'q' | b'Q' | 0x03 | 0x1B) {
                    r_key.store(false, Ordering::Relaxed);
                    break;
                }
            }
        }
    });

    // Hilo 2: Dispara escaneo asincrono segun plataforma
    thread::spawn(move || {
        while r_scan.load(Ordering::Relaxed) {
            if android_env {
                let _ = run_sh("cmd wifi start-scan >/dev/null 2>&1");
                let _ = run_sh(&format!(
                    "wpa_cli -p /data/vendor/wifi/wpa/sockets -i {} scan >/dev/null 2>&1",
                    iface_bg
                ));
            } else {
                let _ = run_sh(&format!("nmcli dev wifi rescan ifname {} >/dev/null 2>&1", iface_bg));
                let _ = run_sh(&format!("wpa_cli -i {} scan >/dev/null 2>&1", iface_bg));
                let _ = run_sh(&format!("iw dev {} scan trigger >/dev/null 2>&1", iface_bg));
            }

            for _ in 0..15 {
                if !r_scan.load(Ordering::Relaxed) {
                    break;
                }
                thread::sleep(Duration::from_millis(100));
            }
        }
    });

    let mut prev_rssi: HashMap<String, i32> = HashMap::new();
    let mut tick: u64 = 0;

    print!("\x1B[?25l");
    let _ = io::stdout().flush();

    while running.load(Ordering::Relaxed) {
        tick += 1;
        let t0 = Instant::now();

        let (source, mut networks) = if android_env {
            if let Some(n) = scan_android_cmd_wifi() {
                ("cmd_wifi", n)
            } else if let Some(n) = scan_wpa_cli(&iface) {
                ("wpa_cli", n)
            } else if let Some(n) = scan_linux_iw(&iface) {
                ("iw", n)
            } else {
                ("none", Vec::new())
            }
        } else if let Some(n) = scan_wpa_cli(&iface) {
            ("wpa_cli", n)
        } else if let Some(n) = scan_linux_iw(&iface) {
            ("iw", n)
        } else if let Some(n) = scan_linux_nmcli(&iface) {
            ("nmcli", n)
        } else {
            ("none", Vec::new())
        };

        let elapsed_ms = t0.elapsed().as_millis();
        networks.sort_by(|a, b| b.rssi.cmp(&a.rssi));

        print!("\x1B[2J\x1B[H");
        println!("=============================================================================");
        println!(
            "  WSPOTWIFI | {} | {} ({} ms) | Scan #{}",
            iface, source, elapsed_ms, tick
        );
        println!("  Press [q], [Esc] or [Ctrl+C] to exit | Real-time Wi-Fi Signal Leaderboard");
        println!("=============================================================================");
        println!(
            "{:<3} {:<20} {:<8} {:<12} {:<6} {:<6} {:<7} {}",
            "#", "SSID", "dBm", "QUALITY", "TREND", "AGE", "BAND", "BSSID"
        );
        println!("-----------------------------------------------------------------------------");

        if networks.is_empty() {
            println!("  [!] No networks detected on {}. Ensure Wi-Fi interface is UP.", iface);
        } else {
            for (idx, net) in networks.iter().take(18).enumerate() {
                let pct = rssi_to_percent(net.rssi);
                let bar = make_bar(pct);
                let (band, ch) = freq_to_band_channel(net.freq);

                let trend = match prev_rssi.get(&net.bssid) {
                    Some(&old) if net.rssi > old => format!("+{}", net.rssi - old),
                    Some(&old) if net.rssi < old => format!("{}", net.rssi - old),
                    Some(_) => "  =  ".to_string(),
                    None => " NEW ".to_string(),
                };

                let display_ssid: String = net.ssid.chars().take(18).collect();

                if idx == 0 {
                    println!(
                        "\x1B[1;32m{:<3} {:<20} {:>4} dBm {} {:<6} {:<6} {:>4}:{:<2} {}\x1B[0m",
                        idx + 1, display_ssid, net.rssi, bar, trend, net.age, band, ch, net.bssid
                    );
                } else {
                    println!(
                        "{:<3} {:<20} {:>4} dBm {} {:<6} {:<6} {:>4}:{:<2} {}",
                        idx + 1, display_ssid, net.rssi, bar, trend, net.age, band, ch, net.bssid
                    );
                }
            }
        }

        println!("-----------------------------------------------------------------------------");
        if let Some(best) = networks.first() {
            println!(
                "  BEST SPOT NOW: {} ({} dBm | {}%)",
                best.ssid,
                best.rssi,
                rssi_to_percent(best.rssi)
            );
        }

        prev_rssi.clear();
        for net in &networks {
            prev_rssi.insert(net.bssid.clone(), net.rssi);
        }

        let _ = io::stdout().flush();

        for _ in 0..8 {
            if !running.load(Ordering::Relaxed) {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
    }

    let _ = Command::new("stty").args(["icanon", "echo"]).status();
    println!("\x1B[?25h\n[wspotwifi] Exited cleanly.");
}