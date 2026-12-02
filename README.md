# 🖥️ Monitor Service

**Controla tu pantalla secundaria sin tocar sus botones.** Consola web local
(Rust + HTML/CSS/JS) en `http://127.0.0.1:8787`: brillo, contraste, volumen,
nitidez, RGB, encendido DDC, simulación OLED, resolución y colocación.

> Probado en CachyOS + KDE Wayland con una KYY 1080p por HDMI (`HDMI-A-1`).
> El proyecto compila y corre en **Linux, Windows y macOS**; cada OS usa su
> backend DDC y la UI oculta sola lo que no aplica.

## ✨ Qué puedes hacer

| Función | Cómo | Notas |
|---|---|---|
| Brillo / contraste / volumen / nitidez | Sliders grandes + botones −/+ | VCP `10`, `12`, `62`, `87` vía DDC |
| Modos de un toque | Noche 🌙 · Día · Cine · OLED | Presets calibrados |
| Simular OLED | Botón Activar/Desactivar + vista previa LCD↔OLED | Guarda tu ajuste y lo restaura al salir |
| Restablecer fábrica | Botón punteado en Panel | Brillo 100 · contraste 50 · vol 100 · nitidez 2 · RGB 38/43/43 · preset User1 · negros 80 |
| Encender / apagar panel | Botones Encender/Apagar (VCP `D6`) | Sin tocar el botón físico |
| Ocultar / mostrar pantalla | Interruptor + Ver/Ocultar (KDE) | Solo Linux |
| Resolución, giro, escala, posición | Selector + botones (KDE) | Solo Linux (`kscreen-doctor`) |

## 🚀 Instalación en 2 minutos

### Linux (recomendado: KDE Wayland)
```bash
# 1. Backend DDC (elige según tu distro)
sudo pacman -S ddcutil        # Arch / CachyOS
# sudo apt install ddcutil    # Debian / Ubuntu
# sudo dnf install ddcutil    # Fedora

# 2. Instalar y arrancar
git clone https://github.com/IngCristianGonzalez/monitor-service.git
cd monitor-service
./install.sh
systemctl --user enable --now monitor-service
# Abre http://127.0.0.1:8787
```

### macOS
```bash
brew install m1ddc   # Apple Silicon (o: brew install ddcctl para Intel)
git clone https://github.com/IngCristianGonzalez/monitor-service.git
cd monitor-service
./install.sh
launchctl load ~/Library/LaunchAgents/com.monitor-service.plist
```

### Windows (PowerShell)
```powershell
# 1. Descarga ControlMyMonitor.exe de NirSoft y ponlo en PATH
#    https://www.nirsoft.net/utils/control_my_monitor.html
git clone https://github.com/IngCristianGonzalez/monitor-service.git
cd monitor-service
.\install.ps1
# Abre http://127.0.0.1:8787
```

## 🧰 Requisitos por OS

| OS | Backend DDC | Resolución / posición / mostrar |
|---|---|---|
| Linux + KDE Wayland | `ddcutil` ✅ soporte completo | `kscreen-doctor` ✅ |
| Windows 10/11 | `ControlMyMonitor.exe` o `ddcutil-win` (en PATH) | No aplica — la UI lo oculta |
| macOS Intel | `ddcctl` (brew) | No aplica |
| macOS Silicon | `m1ddc` (brew) | No aplica |

`GET /api/info` detecta el OS y la UI muestra un aviso con lo que falta
instalar. Si el backend DDC no está en PATH, el servidor responde
`{ok:false}` en vez de colgarse.

## 🔧 Compilar desde fuente

Solo necesitas Rust stable ([rustup.rs](https://rustup.rs)):

```bash
cargo build --release
PORT=8787 DISPLAY_ID=1 ./target/release/monitor-service
```

El binario es único (~2.5 MB): el HTML/CSS/JS va embebido con `include_str!`,
no necesita la carpeta `static/` para correr.

## 🌐 API

| Endpoint | Método | Qué hace |
|---|---|---|
| `/` | GET | UI móvil oscura con iconos SVG |
| `/api/info` | GET | `{os, arch, ddc_available, kscreen_available}` |
| `/api/status` | GET | Brillo/contraste/vol/nitidez/power |
| `/api/set` | POST `{code,value}` | VCP `10,12,62,87,16,18,1A,14,6C,6E,70` |
| `/api/reset` | POST | Restaura los 11 VCP de fábrica de una vez |
| `/api/power` | POST `{on}` | `D6 01` encender / `04` apagar |
| `/api/output` | POST `{enabled}` | Habilita/deshabilita salida KDE (Linux) |
| `/api/modes` | GET | Modos de `HDMI-A-1` (Linux) |
| `/api/mode` | POST `{id}` | Activa resolución (Linux) |
| `/api/rotation` | POST `{value}` | `none/left/right/inverted` (Linux) |
| `/api/scale` | POST `{value}` | `1 / 1.25 / 1.5` (Linux) |
| `/api/layout` | POST `{preset}` | `left/right/clone/noclone` (Linux) |

Ejemplo:
```bash
curl -s http://127.0.0.1:8787/api/status
curl -s -X POST http://127.0.0.1:8787/api/set \
  -H 'Content-Type: application/json' -d '{"code":"10","value":70}'
```

## 📦 Empaquetar releases

```bash
./scripts/package.sh   # genera dist/monitor-service-<os>-<arch>.tar.gz
```

CI listo en `.github/workflows/release.yml` (se sube manual por scope del
token): compila `x86_64-linux`, `x86_64-windows-msvc`, `x86_64-macos` y
`aarch64-macos`.

## ❓ Problemas comunes

* **`ddcutil no respondió`** → instala `ddcutil` y agrega tu usuario al grupo
  `i2c` (`sudo usermod -aG i2c $USER`, luego reinicia sesión).
* **Laptop `eDP-1` no responde a DDC** → normal, los paneles internos no usan
  DDC/CI; usa el control de brillo de KDE en su lugar.
* **Puerto ocupado (`Address in use`)** → ya hay una instancia corriendo:
  `systemctl --user restart monitor-service` o cambia `PORT=8788`.
* **En Windows/macOS no sale resolución** → esperado, esa parte es solo KDE;
  el control DDC de brillo/contraste sí funciona con su backend.

## 🗂️ Estructura

```
monitor-service/
├── src/main.rs        # servidor Axum + endpoints DDC/KDE
├── src/platform.rs    # detección OS + backends
├── static/            # UI móvil (index.html, style.css, app.js)
├── install.sh         # Linux (systemd) + macOS (LaunchAgent)
├── install.ps1        # Windows (tarea al login)
└── scripts/package.sh # empaquetado dist/
```
