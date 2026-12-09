<p align="center">
  <img src="docs/banner.jpg" alt="Cheip OS on a tablet and two phones: the home with its widgets and the Mail app" width="100%">
</p>

> **Xiaomi Poco F1 (`xiaomi-beryllium`) Community Port:** [`sabbirbbs/Cheip-OS-Poco-F1`](https://github.com/sabbirbbs/Cheip-OS-Poco-F1)  
> Full port of **Cheip OS** onto **Xiaomi Poco F1 (`aarch64`, Snapdragon 845)** running postmarketOS (`systemd`) — including Skia OpenGL (`1080×2246 @ 3x`), Rear Camera (`Snapshot` + Portal), Wi-Fi & Bluetooth persistence, PipeWire/PulseAudio Voice Call Mic/Speaker/Earpiece audio, Cellular LTE, Interactive USSD menus, Dual-SIM persistence & quick switch, Bengali fonts, SDSP Sensors, single-window Waydroid `arm64`, and a one-tap **Cheip OS ↔ Phosh UI** desktop toggle shortcut.  
> **See the complete Poco F1 Build, Display Panel (Stock vs Replaced), UI Toggle, & Flash Guide:** [`devices/xiaomi-beryllium/README.md`](devices/xiaomi-beryllium/README.md)
>
> **Upstream Project & Original Author:** Created by **Cheip Studio** at [`cheipstudio-cmyk/cheip-os`](https://github.com/cheipstudio-cmyk/cheip-os) under [**GPL-3.0-or-later**](LICENSE).

<p align="center">
  <a href="https://cheipstudio-cmyk.github.io/cheip-os/"><b>Upstream Website</b></a> ·
  <a href="devices/xiaomi-beryllium/README.md"><b>Poco F1 Install Guide</b></a> ·
  <a href="https://github.com/cheipstudio-cmyk/cheip-os"><b>Upstream Repo</b></a> ·
  <a href="https://t.me/cheipos"><b>Telegram group</b></a> ·
  <a href="https://buymeacoffee.com/M12oPyJwty">Support Upstream Author</a>
</p>

<p align="center">
  <a href="https://buymeacoffee.com/M12oPyJwty"><img src="https://img.shields.io/badge/Buy%20me%20a%20coffee-support%20Cheip%20OS-FFDD00?style=for-the-badge&logo=buymeacoffee&logoColor=black" alt="Buy me a coffee"></a>
</p>

**Recycle your old phone.** Cheip OS is an operating system written in Rust on mainline Linux and postmarketOS, tuned to bring end-of-life devices back to life. A healthy detox, a beautiful system, no more e-waste.

Any phone or tablet whose bootloader can be unlocked can run it. The Lumia 735 runs it upstream, and this repository adds full support for the **Xiaomi Poco F1 (`xiaomi-beryllium`)**.

<p align="center">
  <img src="site/img/first-home.webp" width="19%" alt="First start home with the big clock">
  <img src="site/img/first-custom.webp" width="19%" alt="Customizing the big clock">
  <img src="site/img/first-widgets.webp" width="19%" alt="The big clock with small widgets">
  <img src="site/img/lock.webp" width="19%" alt="Lock screen">
  <img src="site/img/new-switcher.webp" width="19%" alt="Recent apps with the memory they use">
</p>
<p align="center">
  <img src="site/img/pack3-wp0.webp" width="19%" alt="Home on the Petal wallpaper">
  <img src="site/img/wp1.webp" width="19%" alt="Home on the Lagoon wallpaper">
  <img src="site/img/pack1-wp4.webp" width="19%" alt="Colourful icons">
  <img src="site/img/store-android.webp" width="19%" alt="Store, Android apps">
  <img src="site/img/mail.webp" width="19%" alt="Mail, the inbox">
</p>

## What you get

- **A real Linux.** The mainline kernel instead of a vendor kernel frozen years ago, with updates that keep coming over Wi-Fi.
- **Fast on 1 GB.** The home screen and the everyday apps are written in Rust and drawn on the GPU.
- **Android and Linux apps.** One Store with three shelves: Android apps through Waydroid (Aurora Store, F-Droid, VLC, NewPipe), Linux apps (Tuba, Dialect, Console, Chess) and the system's own apps.
- **Yours.** Eleven wallpapers, four icon styles, light and dark, widgets you move like apps, a home grid of 4, 3 or 2 columns.
- **Calm and private.** Detox turns the home quiet. No account, no ads, no analytics.

## Devices

<a href="https://cheipstudio-cmyk.github.io/cheip-os/#works"><img src="https://cheipstudio-cmyk.github.io/cheip-os/devices.svg" alt="Cheip OS devices: official, in testing and in progress, with what works on each" width="100%"></a>

This list updates itself: a pull request for a new device shows up as **in progress**, a merged port as **testing**, and a port becomes **official** once its install steps are tested. Each porter keeps the list of what works on their device in its `device.json`.

Want one ready to go? The **Cheip 735** is a refurbished Lumia 735 with a new battery and a new display, Windows 10 Mobile and Cheip OS side by side: the **Founder Edition** in grey, or the **VIP Edition** with a coloured cover and the Cheip OS logo. Both are in the [shop](https://cheipstudio-cmyk.github.io/cheip-os/#shop).

Something else in a drawer? [Ask for it](https://github.com/cheipstudio-cmyk/cheip-os/issues/new?template=device.yml), or [port it yourself](docs/OFFICIAL-PORTS.md).

## On every device

Current stable version: **0.6.34**.

- Screen and home: widgets, folders, a big clock, portrait and landscape with auto-rotate, every app laid out for a turned phone and for tablets, eleven wallpapers, four icon styles, five icon shapes, light and dark, Night Light, adaptive brightness, gestures or three buttons, smooth GPU graphics, screenshots
- System: quick settings, notifications, lock screen with PIN or pattern, app switcher with memory per app, Do Not Disturb, airplane mode, Detox (one big clock and only the apps you choose), keyboard with copy, paste and clipboard, battery page, compressed swap, signed updates over the air, Windows 10 Mobile kept next to Cheip OS
- Apps: Store with Android and Linux apps, web browser with tabs (YouTube as a light page, videos in under a second), Mail (Gmail, iCloud, Libero, any IMAP mailbox), Files (photos, videos, PDF, Word), Music, Radio and Podcasts, Clock, Calendar, Notes, Calculator, Weather, Sudoku, 2048, Mines

Not ready on any device yet: calls, SMS and mobile data (the modem is the next big job) and the camera.

<p align="center">
<img src="site/img/r/out-l-home.webp" width="46%" alt="Home in landscape"> <img src="site/img/r/out-l-music.webp" width="46%" alt="Music in landscape">
</p>

## Install

Open the [installer](https://cheipstudio-cmyk.github.io/cheip-os/install.html) in Chrome or Edge on a Windows PC, connect the phone and press **Find my phone**: it reads the model and shows the steps for that phone. On the Lumia 735 you need a USB cable and a microSD card; Windows Phone stays on the phone. After the first install, updates arrive on the phone by themselves.

The installer always gives the stable version, the same one phones get over the air.

## Build from source

```sh
cd shell
cargo run                                                    # the shell in a window
cargo test --no-default-features --features screens --lib    # tests
cargo run --release --no-default-features --features screens --bin cheip-screens -- ../screens
```

The last command renders every screen to PNG without a display. The phone image, the armv7 packages and the signed update repository are built in GitHub Actions. More in [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) and [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Port it, help build it

News, test builds and help: join the [Telegram group](https://t.me/cheipos).

Cheip OS is one shell on top of a mainline kernel, so most of the work for a new device is the kernel and nothing else.

- **Never written code? Port it with Claude:** [step by step guide](docs/PORT-WITH-CLAUDE.md) ([italiano](docs/PORT-WITH-CLAUDE.it.md)). From "will my phone work?" to the Cheip bootloader and Cheip OS on screen, with the messages to paste.
- **Bring it to another phone or tablet, the technical way:** [porting guide](docs/PORTING.md). Lumia or Android, from an unlocked bootloader to a pull request.
- **Drivers:** the modem (calls, SMS, data, GPS), the display (real screen off), deep sleep, camera, NFC and wireless charging are open. Where each one starts and how to test it: [contributing](CONTRIBUTING.md).
- **Shell, apps, translations:** [architecture](docs/ARCHITECTURE.md) and [development](docs/DEVELOPMENT.md).
- **How updates reach each device, and what forks should do:** [updates and channels](docs/OTA.md).

## Credits

[postmarketOS](https://nura.eco) (now Nura) and mainline Linux, [BootShim](https://github.com/imbushuo/boot-shim) and [lk2nd](https://github.com/msm8916-mainline/lk2nd) for the boot chain, [WPInternals](https://github.com/ReneLergner/WPinternals) for the unlock, [fastboot.js](https://github.com/kdrag0n/fastboot.js) for the install over USB, [Slint](https://slint.dev) for the interface toolkit, [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons) for the app icons.

## License

[GPL-3.0-or-later](LICENSE). Made by [Cheip Studio](https://cheipstudio.org). Not affiliated with any phone maker; device names are trademarks of their owners. Experimental software, use it at your own risk.
