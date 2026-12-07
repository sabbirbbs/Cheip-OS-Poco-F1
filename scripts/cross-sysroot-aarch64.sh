#!/bin/sh
# Alpine v3.24 aarch64 sysroot for cross-compiling cheip-shell (with Skia)
# Matching postmarketOS v26.06 (Alpine 3.24.4) on Xiaomi Poco F1.
# Usage: cross-sysroot-aarch64.sh DIR
set -e
S=$1
M=https://dl-cdn.alpinelinux.org/alpine/v3.24
curl -fsSL "$M/main/x86_64/" | grep -o 'apk-tools-static-[0-9][^"]*\.apk' | head -1 > /tmp/apkname-aarch64
curl -fsSL "$M/main/x86_64/$(cat /tmp/apkname-aarch64)" | tar -xz -C /tmp sbin/apk.static 2>/dev/null || true
mkdir -p "$S"
/tmp/sbin/apk.static --usermode --arch aarch64 -X "$M/main" -X "$M/community" -U --allow-untrusted --root "$S" --initdb --no-scripts \
	add musl-dev gcc g++ libgcc libstdc++-dev eudev-dev libinput-dev libdrm-dev mesa-dev libxkbcommon-dev fontconfig-dev freetype-dev libseat-dev gstreamer-dev gst-plugins-base-dev
# Skia compiles with --target=aarch64-unknown-linux-musl: link Alpine libstdc++ and gcc dirs
C=$(dirname "$(dirname "$(find "$S/usr/include/c++" -path '*/bits/c++config.h' | head -1)")")
V=$(dirname "$C")
for t in aarch64-unknown-linux-musl aarch64-linux-musl aarch64-alpine-linux-musl; do
	[ -e "$V/$t" ] || ln -s "$(basename "$C")" "$V/$t"
done
G=$(ls -d "$S"/usr/lib/gcc/*/ | head -1)
for t in aarch64-unknown-linux-musl aarch64-linux-musl aarch64-alpine-linux-musl; do
	[ -e "$S/usr/lib/gcc/$t" ] || ln -s "$(basename "$G")" "$S/usr/lib/gcc/$t"
done
