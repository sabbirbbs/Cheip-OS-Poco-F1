# Devices

One folder per device, named by its postmarketOS codename. What goes in a
folder and how to make one: [docs/PORTING.md](../docs/PORTING.md). How a
port becomes official: [docs/OFFICIAL-PORTS.md](../docs/OFFICIAL-PORTS.md).

| Device | Codename | Status | Maintainer |
|---|---|---|---|
| Lumia 735 | `microsoft-superman-lte` | ready | cheipstudio-cmyk |
| Xiaomi Poco F1 | `xiaomi-beryllium` | port | sabbirbbs |

**Status:** `testing` = built with every release, offered only on the test
channel. `ready` = also in the installer and on the stable channel.

The Lumia 735 is still wired straight into `release.yml`, `kernel/`,
`boot/` and `scripts/dtb-lumia.py`; it moves into this folder with the
second device, together with one update file per device.
