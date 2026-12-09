# Xiaomi Poco F1 (`xiaomi-beryllium`) — Cheip OS Port

Port of [**Cheip OS**](https://github.com/cheipstudio-cmyk/cheip-os) (by [Cheip Studio](https://cheipstudio.org)) for the **Xiaomi Poco F1 (`xiaomi-beryllium`, Snapdragon 845 / `aarch64`)** running on top of **postmarketOS** (`systemd`, mainline `sdm845` Linux kernel).

> **Upstream Credit & License:** All core Cheip OS shell, Slint UI, Wayland compositor, and system services are created by **Cheip Studio** ([`cheipstudio-cmyk/cheip-os`](https://github.com/cheipstudio-cmyk/cheip-os)) and licensed under [**GPL-3.0-or-later**](../../LICENSE). This device port adds `xiaomi-beryllium` (`aarch64`) support, cross-compilation tooling, and Poco F1 hardware adaptations.

---

## Hardware Status (Verified on `postmarketOS v26.06` / `7.1.0-rc1-sdm845`)

| Subsystem | Status | Notes |
|---|---|---|
| **Display & GPU** | Working | `1080×2246` @ 60 Hz, Adreno 630 DRM/KMS (`linuxkms-skia-opengl`, `SLINT_SCALE_FACTOR=3`) |
| **Touchscreen** | Working | `libinput` multitouch (`nt36672a` / `ft8719`, depending on panel) |
| **Wi-Fi (`wlan0`)** | Working | Scan, WPA/WPA2 connect (`cheip-helper wifi-connect` via stdin), auto-reconnect |
| **Bluetooth** | Working | `rfkill` + BlueZ `bluetoothctl` via `cheip-helper` |
| **Cellular / SIM** | Working | `ModemManager` (`qrtr0`), LTE mobile data, Voice Calls, SMS |
| **Interactive USSD** | Working | Multi-step `*121#` / `*152#` USSD menus & replies (`1, 2, 3…`) inside `PhoneApp` |
| **Dual-SIM Slot Switch** | Working | Switch physical slot 1 / slot 2 mapped to logical slot 1 via `qmicli` |
| **Audio (Speaker/Earpiece/Mic)** | Working | PipeWire/PulseAudio + `q6voiced` (`VoiceMMode1`), speaker/earpiece call routing & mic mute |
| **Back Camera** | Working | Rear `imx363` + `bu64748` (`libcamera` + PipeWire + `xdg-desktop-portal` + GNOME `Snapshot`) |
| **Front Camera** | Not available | `cci@ac4a000/i2c-bus@1` and front sensor driver are not wired in mainline SDM845 DT yet |
| **Sensors** | Working | Accelerometer (auto-rotate) & Ambient Light (adaptive brightness) via `iio-sensor-proxy` + Polkit |
| **USB Networking / SSH** | Working | RNDIS `usb0` (`172.16.42.1`) |
| **UI Engine Toggle** | Working | One-tap switch between **Cheip OS** (`Phosh UI` icon) and stock **Phosh** (`Cheip OS` icon) |
| **Android Apps (Waydroid)** | Working | Single-window compositor integration, on-screen keyboard toggle, & `waydroid_arm64` setup |

---

## Display Panel Guide (Original Stock Display vs Replaced Display)

Poco F1 phones exist with both original factory panels and aftermarket replacement panels. Verify your panel on postmarketOS **before** installing Cheip OS:

### 1. Original / Stock Factory Displays
- Factory Poco F1 units ship with either **Tianma (`dsi_tianma_fhd_nt36672a_video_display` + Novatek `nt36672a` touch)** or **EBBG (`ebbg` + FocalTech `ft8719` touch)**.
- Standard upstream **postmarketOS (`xiaomi-beryllium`)** supports both original panels out of the box.
- **Process:** Install stock postmarketOS (`systemd`, mainline `sdm845`), confirm display (`1080×2246`) and touch work in Phosh/console, then follow the **Build & Install** steps below—no extra panel tweaks are needed.

### 2. Replaced / Aftermarket Hybrid Displays
- Many replacement screens advertise one panel in bootloader `cmdline` (`cat /proc/cmdline` → e.g. `msm_drm.dsi_display0=dsi_tianma_fhd_nt36672a_video_display:`) while using a different I2C touch controller (for example, `ft8719` instead of `nt36672a`).
- **How to check your hardware on the phone:**
  ```sh
  cat /proc/cmdline | tr ' ' '\n' | grep dsi_display
  cat /sys/bus/i2c/devices/*/name | sort -u
  cat /sys/class/drm/card0-DSI-1/modes
  ```
- **Process:** Make sure your **postmarketOS kernel / Device Tree** matches your actual replacement panel + touch IC so DRM/KMS and `libinput` (`/dev/input/event*`) already work cleanly. Because Cheip OS runs directly on mainline `linuxkms-skia-opengl` + `libinput`, once postmarketOS itself shows graphics and registers touch, Cheip OS works identically at `1080×2246 @ 3x` with no shell changes required.

---

## Dual-Boot & `/boot` Safety

- `deploy.sh` and `cheip-helper` only modify Cheip OS userspace files on the **Linux root filesystem**.
- Kernel images, initramfs, DTBs, `/boot`, and Android / dual-boot partitions (`triboot`, etc.) are **never touched**, so existing dual-boot setups remain completely intact.

---

## Switching Between Cheip OS and Stock Phosh UI

Cheip OS runs on top of your existing postmarketOS installation without removing **Phosh** or **greetd/phrog**. You can switch freely between the two UI engines at any time (and the chosen UI persists across reboots):

- **From Cheip OS → Phosh:** Tap **Phosh UI** on the Cheip OS home screen.
- **From Phosh → Cheip OS:** Open **Cheip OS** in the Phosh app drawer (`/usr/share/applications/cheip-switch-ui.desktop`).
- **From SSH / terminal:**
  ```sh
  sudo /usr/libexec/cheip/cheip-helper switch-ui phosh   # switch to Phosh
  sudo /usr/libexec/cheip/cheip-helper switch-ui cheip   # switch back to Cheip OS
  sudo /usr/libexec/cheip/cheip-helper switch-ui status  # show active UI (cheip or phosh)
  ```

`switch-ui` runs in a detached systemd unit (`cheip-ui-switch`) and cleanly stops Waydroid, switches between `cheip-pulseaudio` and `pipewire-pulse`, restores/enables stock `xdg-desktop-portal` units and GTK headerbar buttons (`gtk-decoration-layout`), switches VTs (`tty1` ↔ `tty7`), and enables the selected display manager (`cheip-shell.service` ↔ `greetd.service`).

---

## Summary of Poco F1 Porting & Fixes

- **Skia OpenGL + `3x` Scaling:** Runs on Adreno 630 mainline DRM/KMS (`SLINT_BACKEND=linuxkms-skia-opengl`, `SLINT_SCALE_FACTOR=3`), with dynamic `wl_output` scale matching `1080×2246`.
- **Rear Camera (`Snapshot` + Portal):** Configured `cheip-portals.conf` (`default=gtk;`, `FileChooser=cheip;`), systemd user portal overrides (`xdg-desktop-portal` / `xdg-desktop-portal-gtk` outside `graphical-session.target`), Cairo renderer for `snapshot`, and PipeWire `PermissionStore` camera permission.
- **Voice Call Audio & `q6voiced`:** Configures `alsa_card.platform-sound` (`Voice Call (Headphones, Mic, Speaker)`), unlocks Mic TX mute (`ADC1 Switch`, `ADC2 Switch`, `DEC1 MUX`), and handles Speaker vs Earpiece routing + mic mute in `voice.rs`.
- **Cellular, SIM Persistence, Interactive USSD, & Wi-Fi:** Keeps `ModemManager` enabled when mobile data is toggled off, persists active SIM slot (`msm-modem-uim-selection` + Teletalk/Grameenphone quick-switch icons), persists Wi-Fi/Bluetooth/Mobile Data state across reboots, adds async multi-step USSD menu handling (`*121#` → `1, 2, 3…`), fixes NetworkManager `dnsmasq` IPv4/IPv6 filter delays, and writes WPA/WPA2 Wi-Fi profiles via `cheip-helper` stdin.
- **Bengali Script & Waydroid `arm64`:** Ships `99-cheip-bengali.conf` (`Noto Sans Bengali`), fixes black-screen subsurface/app_id compositing in `ctl_wl.rs` for single-window Waydroid apps, and integrates keyboard toggle + back navigation.
- **Qualcomm SDSP Sensors:** Adds Polkit rule `50-cheip-sensors.rules` and `iio-sensor-proxy` support for Auto-Rotate and Adaptive Brightness.

---

## Prerequisites (postmarketOS Base System)

1. An unlocked **Xiaomi Poco F1 (`xiaomi-beryllium`)** running **postmarketOS (`systemd`, `aarch64`, mainline `sdm845` kernel)** — installed using `pmbootstrap` (`pmbootstrap init` → select `xiaomi` / `beryllium`, `systemd`) or a prebuilt postmarketOS systemd image.
2. Connect the phone to your Linux PC via USB (`ssh user@172.16.42.1`, with `sudo` access).
3. *(Recommended)* Back up your Linux root filesystem before modifying system services.
4. Install runtime packages on the phone:
   ```sh
   sudo apk add snapshot gst-plugins-good gst-plugins-bad pipewire-spa-libcamera \
       xdg-desktop-portal xdg-desktop-portal-gtk waydroid mupdf-tools yt-dlp nodejs \
       iio-sensor-proxy dbus-x11 font-noto-bengali
   ```

---

## Build from Source & Install onto Poco F1

### 1. Clone the repository
```sh
git clone https://github.com/sabbirbbs/Cheip-OS-Poco-F1.git
cd Cheip-OS-Poco-F1
```

### 2. Install host build dependencies & Rust `aarch64` target
```sh
sudo apt update
sudo apt install -y clang lld llvm libclang-dev pkg-config ninja-build fakeroot curl python3 git
rustup target add aarch64-unknown-linux-musl
```

### 3. Build the Alpine `aarch64` sysroot & cross-compile binaries
```sh
./devices/xiaomi-beryllium/build.sh
```
*(Creates `.build/sysroot-aarch64` on first run and outputs stripped `dist-beryllium/cheip-shell` and `dist-beryllium/cheip-gpuflip`.)*

### 4. Deploy to the phone over USB
`deploy.sh` stages only Cheip OS binaries, portal configs, polkit rules, desktop entries, and systemd units onto the phone's Linux rootfs without modifying `/boot` or existing directory ownership:
```sh
./devices/xiaomi-beryllium/deploy.sh user@172.16.42.1
```

### 5. Enable Cheip OS as the default graphical shell
SSH into the phone (`ssh user@172.16.42.1`) and run:
```sh
sudo loginctl enable-linger user
sudo /usr/libexec/cheip/cheip-helper switch-ui cheip
```

To revert back to Phosh at any time, tap **Phosh UI** on the home screen or run:
```sh
sudo /usr/libexec/cheip/cheip-helper switch-ui phosh
```

---

## Setting up Android Apps (Waydroid)

1. Connect the phone to Wi-Fi (**Settings → Internet**).
2. Open **Settings → Android apps → Set up** (or run `sudo /usr/libexec/cheip/cheip-helper android setup`).
3. This downloads the official **`waydroid_arm64`** (`VANILLA` + `MAINLINE`) images (~700 MB) and starts `waydroid-container.service`.

---

## Files in `devices/xiaomi-beryllium/`

- [`device.json`](device.json) — Device metadata & capabilities (`python3 tools/device_check.py devices/xiaomi-beryllium`).
- [`build.sh`](build.sh) — Self-contained `aarch64` sysroot & binary builder.
- [`install.json`](install.json) — Structured install metadata ([`docs/OFFICIAL-PORTS.md`](../../docs/OFFICIAL-PORTS.md)).
- [`deploy.sh`](deploy.sh) — Safe rootfs-only deployment script.
- [`files/cheip-shell.service`](files/cheip-shell.service) — Systemd service unit for `cheip-shell`.
- [`files/cheip-pre-beryllium`](files/cheip-pre-beryllium) — Root pre-start script (DRM, input, backlight, WWAN/ModemManager auto-enable, voice mic TX unmute).
- [`files/cheip-session-beryllium`](files/cheip-session-beryllium) — Session environment (`linuxkms-skia-opengl`, `SLINT_SCALE_FACTOR=3`, PulseAudio Speaker profile, portal environment).
- [`files/cheip-helper-beryllium`](files/cheip-helper-beryllium) — Privileged helper wrapper (Wi-Fi keyfile writer, SIM slot switching, Waydroid `arm64`, UI engine switcher, systemd power control).
- [`files/cheip-switch-ui.desktop`](files/cheip-switch-ui.desktop) — Phosh app-drawer desktop shortcut to switch back to Cheip OS.
- [`files/50-cheip-sensors.rules`](files/50-cheip-sensors.rules) — Polkit rule granting `iio-sensor-proxy` access.
- [`files/90-cheip-beryllium.rules`](files/90-cheip-beryllium.rules) — udev backlight/LED group permissions.
- [`files/99-cheip-wifi.conf`](files/99-cheip-wifi.conf) & [`files/50-dns-filter-disable.sh`](files/50-dns-filter-disable.sh) — Wi-Fi power-save & `dnsmasq` IPv4/IPv6 filter fixes.
- [`files/99-cheip-bengali.conf`](files/99-cheip-bengali.conf) — Fontconfig setup for Bengali (`Noto Sans Bengali`).
- [`files/52_waydroid.nft`](files/52_waydroid.nft) — nftables forwarding rules for Waydroid networking.
- [`files/cheip-sudoers`](files/cheip-sudoers) — NOPASSWD rule restricted to `/usr/libexec/cheip/cheip-helper`.
- [`files/xdg-desktop-portal.service`](files/xdg-desktop-portal.service) & [`files/xdg-desktop-portal-gtk.service`](files/xdg-desktop-portal-gtk.service) — User portal service units for Camera (`Snapshot`) access.
- [`files/waydroid-container.service`](files/waydroid-container.service) — Systemd service for `id.waydro.Container`.
- [`files/msm-modem-uim-selection`](files/msm-modem-uim-selection) — Persistent SIM slot selection helper.
