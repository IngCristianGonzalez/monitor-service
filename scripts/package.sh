#!/usr/bin/env bash
set -e
APP=monitor-service
VER=$(grep '^version' Cargo.toml | head -1 | cut -d'"' -f2)
mkdir -p dist
cargo build --release
OS=$(uname -s | tr '[:upper:]' '[:lower:]')
ARCH=$(uname -m)
OUT="dist/${APP}-${OS}-${ARCH}.zip"
rm -f "$OUT"
cd target/release
zip -r "../../$OUT" "$APP" 2>/dev/null || tar -czf "../../dist/${APP}-${OS}-${ARCH}.tar.gz" "$APP"
cd ../..
cp README.md dist/ 2>/dev/null || true
cp ~/.config/systemd/user/$APP.service dist/ 2>/dev/null || cp install.sh dist/ 2>/dev/null || true
echo "Paquete: $OUT (v$VER)"
ls -lh dist/
