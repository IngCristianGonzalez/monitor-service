#!/usr/bin/env bash
set -e
APP=monitor-service
PORT=${PORT:-8787}
cargo build --release
BIN="$(pwd)/target/release/$APP"
mkdir -p ~/.local/bin
cp "$BIN" ~/.local/bin/
mkdir -p ~/.config/systemd/user
cat > ~/.config/systemd/user/$APP.service <<EOF
[Unit]
Description=Control pantalla secundaria sin botones
After=graphical-session.target
Wants=graphical-session.target
[Service]
Type=simple
ExecStart=$HOME/.local/bin/$APP
Environment=DISPLAY_ID=1
Environment=PORT=$PORT
Restart=on-failure
RestartSec=3
[Install]
WantedBy=default.target
EOF
mkdir -p ~/Library/LaunchAgents
cat > ~/Library/LaunchAgents/com.$APP.plist <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>com.$APP</string>
<key>ProgramArguments</key><array><string>$HOME/.local/bin/$APP</string></array>
<key>EnvironmentVariables</key><dict><key>PORT</key><string>$PORT</string><key>DISPLAY_ID</key><string>1</string></dict>
<key>RunAtLoad</key><true/>
<key>KeepAlive</key><true/>
</dict></plist>
EOF
echo "Listo. Linux: systemctl --user enable --now $APP"
echo "macOS: launchctl load ~/Library/LaunchAgents/com.$APP.plist"
echo "Abre http://127.0.0.1:$PORT"
