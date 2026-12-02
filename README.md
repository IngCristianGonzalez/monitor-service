# Monitor Service

Consola web local para controlar la pantalla secundaria sin tocar sus botones
físicos. Rust + HTML/CSS/JS en `http://127.0.0.1:8787`: brillo, contraste,
volumen, nitidez, RGB, encendido DDC, simulación OLED, resolución y colocación.

Probado en CachyOS + KDE Wayland con monitor KYY 1080p por HDMI (`HDMI-A-1`).
Compila y corre en Linux, Windows y macOS; cada sistema usa su backend DDC y
la interfaz oculta automáticamente lo que no aplica.

## Funciones

| Función | Detalle |
|---|---|
| Brillo / contraste / volumen / nitidez | Sliders grandes con botones −/+ (VCP `10`, `12`, `62`, `87`) |
| Modos de un toque | Noche, Día, Cine y OLED con presets calibrados |
| Simular OLED | Activa negros profundos y color vivo; guarda el ajuste actual y lo restaura al salir. Incluye vista previa LCD frente a OLED |
| Restablecer fábrica | Restaura de una vez: brillo 100, contraste 50, volumen 100, nitidez 2, RGB 38/43/43, preset User1 y niveles de negro 80 |
| Encender / apagar panel | VCP `D6` (`01`/`04`), sin tocar el botón físico |
| Ocultar / mostrar pantalla | Interruptor y botones Ver/Ocultar (solo Linux + KDE) |
| Resolución, giro, escala y posición | Selector y botones vía `kscreen-doctor` (solo Linux + KDE) |

## Instalación

### Linux (KDE Wayland, soporte completo)

```bash
# 1. Backend DDC según tu distro
sudo pacman -S ddcutil        # Arch / CachyOS
# sudo apt install ddcutil    # Debian / Ubuntu
# sudo dnf install ddcutil    # Fedora

# Si ddcutil no responde, agrega tu usuario al grupo i2c y reinicia sesión:
# sudo usermod -aG i2c $USER

# 2. Instalar y arrancar
git clone https://github.com/IngCristianGonzalez/monitor-service.git
cd monitor-service
./install.sh
systemctl --user enable --now monitor-service
# Abre http://127.0.0.1:8787
```

### macOS

```bash
brew install m1ddc   # Apple Silicon
# brew install ddcctl  # Intel

git clone https://github.com/IngCristianGonzalez/monitor-service.git
cd monitor-service
./install.sh
launchctl load ~/Library/LaunchAgents/com.monitor-service.plist
```

### Windows (PowerShell)

```powershell
# 1. Descarga ControlMyMonitor.exe de NirSoft y ponlo en PATH:
#    https://www.nirsoft.net/utils/control_my_monitor.html

git clone https://github.com/IngCristianGonzalez/monitor-service.git
cd monitor-service
.\install.ps1
# Abre http://127.0.0.1:8787
```

## Requisitos por sistema

| Sistema | Backend DDC | Resolución / posición / mostrar |
|---|---|---|
| Linux + KDE Wayland | `ddcutil` (soporte completo) | `kscreen-doctor` (soporte completo) |
| Windows 10/11 | `ControlMyMonitor.exe` o `ddcutil-win` en PATH | No aplica, la interfaz lo oculta |
| macOS Intel | `ddcctl` vía brew | No aplica |
| macOS Apple Silicon | `m1ddc` vía brew | No aplica |

`GET /api/info` detecta el sistema y la interfaz muestra qué falta instalar.
Si el backend DDC no está en PATH, el servidor responde `{ok:false}` en lugar
de colgarse.

## Compilar desde fuente

Solo necesitas Rust stable ([rustup.rs](https://rustup.rs)):

```bash
cargo build --release
PORT=8787 DISPLAY_ID=1 ./target/release/monitor-service
```

El binario es único (aprox. 2.5 MB): el HTML/CSS/JS va embebido con
`include_str!`, no necesita la carpeta `static/` para ejecutarse.

## API

| Endpoint | Método | Descripción |
|---|---|---|
| `/` | GET | Interfaz móvil oscura con iconos SVG |
| `/api/info` | GET | `{os, arch, ddc_available, kscreen_available}` |
| `/api/status` | GET | Brillo, contraste, volumen, nitidez y encendido |
| `/api/set` | POST `{code, value}` | Un VCP: `10, 12, 62, 87, 16, 18, 1A, 14, 6C, 6E, 70` |
| `/api/reset` | POST | Restaura los 11 VCP de fábrica de una vez |
| `/api/power` | POST `{on}` | `D6 01` encender, `04` apagar |
| `/api/output` | POST `{enabled}` | Habilita/deshabilita la salida (solo Linux) |
| `/api/modes` | GET | Modos de `HDMI-A-1` (solo Linux) |
| `/api/mode` | POST `{id}` | Activa una resolución (solo Linux) |
| `/api/rotation` | POST `{value}` | `none`, `left`, `right`, `inverted` (solo Linux) |
| `/api/scale` | POST `{value}` | `1`, `1.25`, `1.5` (solo Linux) |
| `/api/layout` | POST `{preset}` | `left`, `right`, `clone`, `noclone` (solo Linux) |

Ejemplos:

```bash
curl -s http://127.0.0.1:8787/api/status
curl -s -X POST http://127.0.0.1:8787/api/set \
  -H 'Content-Type: application/json' -d '{"code":"10","value":70}'
curl -s -X POST http://127.0.0.1:8787/api/reset
```

## Empaquetar releases

```bash
./scripts/package.sh
# genera dist/monitor-service-<os>-<arch>.tar.gz
```

Hay un workflow de CI listo en `.github/workflows/release.yml` (se mantiene
en local porque el token actual no tiene scope `workflow`; súbelo desde la
web si lo necesitas). Compila `x86_64-linux`, `x86_64-windows-msvc`,
`x86_64-macos` y `aarch64-macos`.

## Problemas comunes

* `ddcutil no respondió`: instala `ddcutil` y agrega tu usuario al grupo `i2c`
  (`sudo usermod -aG i2c $USER`), luego cierra y abre sesión.
* El panel interno (`eDP-1`) no responde a DDC: es normal, los paneles de
  laptop no usan DDC/CI. Usa el control de brillo de KDE para ese.
* Puerto ocupado (`Address in use`): ya hay una instancia corriendo. Usa
  `systemctl --user restart monitor-service` o cambia el puerto con
  `PORT=8788`.
* En Windows/macOS no aparece resolución ni posición: es esperado, esa parte
  es solo de KDE. El control DDC de imagen sí funciona con su backend.

## Estructura

```
monitor-service/
├── src/main.rs         # servidor Axum y endpoints DDC/KDE
├── src/platform.rs     # detección de OS y backends
├── static/             # interfaz (index.html, style.css, app.js)
├── install.sh          # Linux (systemd) y macOS (LaunchAgent)
├── install.ps1         # Windows (tarea al inicio de sesión)
└── scripts/package.sh  # empaquetado en dist/
```
