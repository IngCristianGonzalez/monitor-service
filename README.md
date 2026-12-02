# Monitor Service

Consola web local para controlar la pantalla secundaria sin tocar sus botones
físicos. Rust + HTML/CSS/JS en `http://127.0.0.1:8787`: brillo, contraste,
volumen, nitidez, RGB, encendido DDC, simulación OLED, resolución y colocación.

Probado en CachyOS + KDE Wayland con monitor KYY 1080p por HDMI (`HDMI-A-1`).
Compila y corre en Linux, Windows y macOS; cada sistema usa su backend DDC y
la interfaz oculta automáticamente lo que no aplica.

El control se basa en el estándar DDC/CI y el conjunto de comandos MCCS de
VESA (VESA, 2017), que permite ajustar parámetros del monitor por software en
lugar de los botones físicos.

## Funciones

| Función | Detalle |
|---|---|
| Brillo / contraste / volumen / nitidez | Sliders grandes con botones −/+ (VCP `10`, `12`, `62`, `87`) (Rockowitz, 2024) |
| Modos de un toque | Noche, Día, Cine y OLED con presets calibrados |
| Simular OLED | Activa negros profundos y color vivo; guarda el ajuste actual y lo restaura al salir. Incluye vista previa LCD frente a OLED |
| Restablecer fábrica | Restaura de una vez: brillo 100, contraste 50, volumen 100, nitidez 2, RGB 38/43/43, preset User1 y niveles de negro 80 |
| Encender / apagar panel | VCP `D6` (`01`/`04`), sin tocar el botón físico (Rockowitz, 2024) |
| Ocultar / mostrar pantalla | Interruptor y botones Ver/Ocultar (solo Linux + KDE) (KDE, 2024) |
| Resolución, giro, escala y posición | Selector y botones vía `kscreen-doctor` (solo Linux + KDE) (KDE, 2024) |

## Instalación

### Linux (KDE Wayland, soporte completo)

```bash
# 1. Backend DDC según tu distro (Rockowitz, 2024)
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
brew install m1ddc   # Apple Silicon (Wayne, 2024)
# brew install ddcctl  # Intel (Nielsen, 2023)

git clone https://github.com/IngCristianGonzalez/monitor-service.git
cd monitor-service
./install.sh
launchctl load ~/Library/LaunchAgents/com.monitor-service.plist
```

### Windows (PowerShell)

```powershell
# 1. Descarga ControlMyMonitor.exe de NirSoft y ponlo en PATH (Sofer, 2024):
#    https://www.nirsoft.net/utils/control_my_monitor.html

git clone https://github.com/IngCristianGonzalez/monitor-service.git
cd monitor-service
.\install.ps1
# Abre http://127.0.0.1:8787
```

## Requisitos por sistema

| Sistema | Backend DDC | Resolución / posición / mostrar |
|---|---|---|
| Linux + KDE Wayland | `ddcutil` (soporte completo) (Rockowitz, 2024) | `kscreen-doctor` (KDE, 2024) |
| Windows 10/11 | `ControlMyMonitor.exe` o `ddcutil-win` en PATH (Sofer, 2024) | No aplica, la interfaz lo oculta |
| macOS Intel | `ddcctl` vía brew (Nielsen, 2023) | No aplica |
| macOS Apple Silicon | `m1ddc` vía brew (Wayne, 2024) | No aplica |

`GET /api/info` detecta el sistema y la interfaz muestra qué falta instalar.
Si el backend DDC no está en PATH, el servidor responde `{ok:false}` en lugar
de colgarse.

## Compilar desde fuente

Solo necesitas Rust stable (Klabnik y Nichols, 2023):

```bash
cargo build --release
PORT=8787 DISPLAY_ID=1 ./target/release/monitor-service
```

El servidor usa Axum sobre Tokio para el enrutado asíncrono (Tokio, 2024).
El binario es único (aprox. 2.5 MB): el HTML/CSS/JS va embebido con
`include_str!`, no necesita la carpeta `static/` para ejecutarse.

## API

| Endpoint | Método | Descripción |
|---|---|---|
| `/` | GET | Interfaz móvil oscura con iconos SVG |
| `/api/info` | GET | `{os, arch, ddc_available, kscreen_available}` |
| `/api/status` | GET | Brillo, contraste, volumen, nitidez y encendido |
| `/api/set` | POST `{code, value}` | Un VCP: `10, 12, 62, 87, 16, 18, 1A, 14, 6C, 6E, 70` (Rockowitz, 2024) |
| `/api/reset` | POST | Restaura los 11 VCP de fábrica de una vez |
| `/api/power` | POST `{on}` | `D6 01` encender, `04` apagar |
| `/api/output` | POST `{enabled}` | Habilita/deshabilita la salida (solo Linux) (KDE, 2024) |
| `/api/modes` | GET | Modos de `HDMI-A-1` (solo Linux) (KDE, 2024) |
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

* `ddcutil no respondió`: instala `ddcutil` (Rockowitz, 2024) y agrega tu
  usuario al grupo `i2c` (`sudo usermod -aG i2c $USER`), luego cierra y abre
  sesión.
* El panel interno (`eDP-1`) no responde a DDC: es normal, los paneles de
  laptop no exponen DDC/CI; usa el control de brillo del compositor en su
  lugar.
* Puerto ocupado (`Address in use`): ya hay una instancia corriendo. Usa
  `systemctl --user restart monitor-service` o cambia el puerto con
  `PORT=8788`.
* En Windows/macOS no aparece resolución ni posición: es esperado, esa parte
  es solo de KDE (KDE, 2024). El control DDC de imagen sí funciona con su
  backend.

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

## Referencias (estilo Harvard)

KDE (2024) *KScreen Doctor: change the screen setup from the command line*.
Disponible en: https://invent.kde.org/plasma/libkscreen/-/blob/master/src/kscreen-doctor.cpp
(Accedido: 2 diciembre 2026).

Klabnik, S. y Nichols, C. (2023) *The Rust programming language*. 2nd edn.
San Francisco: No Starch Press. Disponible en: https://doc.rust-lang.org/book/
(Accedido: 2 diciembre 2026).

Nielsen, J. (2023) *ddcctl: DDC monitor controls for macOS*. Disponible en:
https://github.com/kfix/ddcctl (Accedido: 2 diciembre 2026).

Rockowitz, S. (2024) *ddcutil: monitor settings from the command line*.
Disponible en: http://www.ddcutil.com/ (Accedido: 2 diciembre 2026).

Sofer, N. (2024) *ControlMyMonitor*. NirSoft. Disponible en:
https://www.nirsoft.net/utils/control_my_monitor.html
(Accedido: 2 diciembre 2026).

Tokio (2024) *Axum: web framework for Rust*. Disponible en:
https://github.com/tokio-rs/axum (Accedido: 2 diciembre 2026).

VESA (2017) *Monitor Control Command Set (MCCS) standard, version 2.2a*.
San Jose: Video Electronics Standards Association.

Wayne, C. (2024) *m1ddc: DDC monitor controls for Apple Silicon Macs*.
Disponible en: https://github.com/waydabber/m1ddc
(Accedido: 2 diciembre 2026).
