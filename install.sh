#!/usr/bin/env sh
set -e

echo "[*] Building wspotwifi in release mode..."
cargo build --release

if [ -d "/data/data/com.termux/files/usr/bin" ]; then
    echo "[*] Termux environment detected. Installing binary and Magisk root wrapper..."
    su -c "cp target/release/wspotwifi /data/local/tmp/wspotwifi-bin && chmod 755 /data/local/tmp/wspotwifi-bin && chown root:root /data/local/tmp/wspotwifi-bin"

    cat << 'EOF' > /data/data/com.termux/files/usr/bin/wspotwifi
#!/data/data/com.termux/files/usr/bin/bash
if [ "$(id -u)" != "0" ]; then
    SU_BIN=$(command -v su || echo "/system/bin/su")
    exec "$SU_BIN" -c "/system/bin/sh -c '/data/local/tmp/wspotwifi-bin'"
else
    exec /data/local/tmp/wspotwifi-bin
fi
EOF
    chmod 755 /data/data/com.termux/files/usr/bin/wspotwifi
    echo "[+] Installed! Run 'wspotwifi' in Termux."
else
    echo "[*] Standard Linux environment detected. Installing to /usr/local/bin/wspotwifi..."
    if [ "$(id -u)" -eq 0 ]; then
        cp target/release/wspotwifi /usr/local/bin/wspotwifi
        chmod 755 /usr/local/bin/wspotwifi
    else
        sudo cp target/release/wspotwifi /usr/local/bin/wspotwifi
        sudo chmod 755 /usr/local/bin/wspotwifi
    fi
    echo "[+] Installed! Run 'sudo wspotwifi' to start."
fi