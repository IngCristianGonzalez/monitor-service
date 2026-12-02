# Monitor Service — secundaria sin botones (Rust + HTML/CSS/JS)

Consola local en `http://127.0.0.1:8787` para la pantalla secundaria.
Brillo, contraste, volumen, nitidez, RGB, encendido DDC, resolución y colocación.

## Requisitos por OS

| OS | Backend DDC | Resolución/posición |
|---|---|---|
| Linux (KDE Wayland) | `ddcutil` | `kscreen-doctor` (soporte completo) |
| Windows 10/11 | `ControlMyMonitor.exe` (NirSoft) o `ddcutil-win` en PATH | No aplica (la UI oculta esa parte) |
| macOS Intel | `ddcctl` (brew) | No aplica |
| macOS Apple Silicon | `m1ddc` (brew) | No aplica |

El servidor detecta solo (`/api/info`) y oculta lo no soportado. DDC funciona
si la herramienta está en PATH; si no, la UI avisa qué instalar.

## Instalación rápida

### Linux
```bash
# Arch/CachyOS
sudo pacman -S ddcutil
# Debian/Ubuntu/Fedora: sudo apt install ddcutil / sudo dnf install ddcutil
./install.sh
systemctl --user enable --now monitor-service
```

### macOS
```bash
# Intel
brew install ddcctl
# Apple Silicon
brew install m1ddc
./install.sh
launchctl load ~/Library/LaunchAgents/com.monitor-service.plist
```

### Windows (PowerShell admin para instalar servicio, o doble clic para probar)
```powershell
# 1. Descarga ControlMyMonitor.exe de NirSoft y ponlo en PATH
#    https://www.nirsoft.net/utils/control_my_monitor.html
# 2. Compila o descarga monitor-service.exe
.\install.ps1
# Abrir http://127.0.0.1:8787
```

## Compilar desde fuente (los 3 OS)

Necesitas Rust stable (https://rustup.rs):

```bash
cargo build --release
./target/release/monitor-service
# variables: PORT=8787 DISPLAY_ID=1
```

Binario único: el HTML/CSS/JS va embebido (`include_str!`), no necesita carpeta `static` en runtime.

## Endpoints

* `GET /` UI móvil oscura
* `GET /api/info` → `{os, ddc_available, kscreen_available}`
* `GET /api/status` → brillo/contraste/vol/nitidez/power (ddcutil display 1 en Linux)
* `POST /api/set {code,value}` → códigos `10,12,62,87,16,18,1A,14,6C,6E,70`
* `POST /api/power {on}` → D6 01/04
* `POST /api/output {enabled}` → kscreen (solo Linux)
* `GET /api/modes` / `POST /api/mode,rotation,scale,layout` → solo Linux/KDE

## Empaquetar releases

```bash
./scripts/package.sh
# genera dist/monitor-service-<os>-<arch>.zip con binario + README + servicios
```

CI: `.github/workflows/release.yml` compila `x86_64-linux`, `x86_64-windows-msvc`,
`x86_64-macos` y `aarch64-macos`.
