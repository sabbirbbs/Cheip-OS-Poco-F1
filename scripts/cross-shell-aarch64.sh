#!/bin/sh
# Cross-compile cheip-shell and cheip-gpuflip for aarch64 Alpine musl (Poco F1) with Skia+OpenGL.
# Usage: cross-shell-aarch64.sh SYSROOT OUT_SHELL [OUT_GPUFLIP] [strip]
set -e
SYSROOT=$(readlink -f "$1")
OUT=$(realpath -m "$2")
OUT_GPU=${3:+$(realpath -m "$3")}
STRIP_FLAG=${4:-}
T=aarch64-alpine-linux-musl

cat > /tmp/cc-aarch64 <<EOF
#!/bin/sh
for a do shift; case "\$a" in --target=*|-march=*|-mcpu=*|-I/usr/include/freetype2) ;; *) set -- "\$@" "\$a" ;; esac; done
exec clang --target=$T --sysroot=$SYSROOT -fuse-ld=lld "\$@"
EOF
chmod +x /tmp/cc-aarch64

cat > /tmp/cxx-aarch64 <<EOF
#!/bin/sh
for a do shift; case "\$a" in --target=*|-march=*|-mcpu=*|-I/usr/include/c++*|-I/usr/include/freetype2) ;; *) set -- "\$@" "\$a" ;; esac; done
exec clang++ --target=$T --sysroot=$SYSROOT -Wno-invalid-constexpr -fuse-ld=lld "\$@"
EOF
chmod +x /tmp/cxx-aarch64

export CLANGCC=/tmp/cc-aarch64
export CLANGCXX=/tmp/cxx-aarch64
export CC_aarch64_unknown_linux_musl=/tmp/cc-aarch64
export CXX_aarch64_unknown_linux_musl=/tmp/cxx-aarch64
export AR_aarch64_unknown_linux_musl=llvm-ar
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=/tmp/cc-aarch64
export RUSTFLAGS="-C target-feature=-crt-static"
export CARGO_PROFILE_RELEASE_STRIP=false
export PKG_CONFIG_ALLOW_CROSS=1
export PKG_CONFIG_SYSROOT_DIR="$SYSROOT"
export PKG_CONFIG_LIBDIR="$SYSROOT/usr/lib/pkgconfig:$SYSROOT/usr/share/pkgconfig"
export SDKTARGETSYSROOT="$SYSROOT"
export BINDGEN_EXTRA_CLANG_ARGS="--target=$T --sysroot=$SYSROOT -isystem $SYSROOT/usr/include/c++/15.2.0 -isystem $SYSROOT/usr/include/c++/15.2.0/aarch64-alpine-linux-musl -Wno-invalid-constexpr"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT/shell"
cargo build --release --target aarch64-unknown-linux-musl --no-default-features --features device-skia --bin cheip-shell
cp target/aarch64-unknown-linux-musl/release/cheip-shell "$OUT"
if [ "$STRIP_FLAG" = strip ]; then
	llvm-strip "$OUT"
fi
file "$OUT"

if [ -n "$OUT_GPU" ]; then
	OUT_GPU=$(realpath -m "$OUT_GPU")
	/tmp/cc-aarch64 -O2 $(pkg-config --cflags libdrm) "$ROOT/tools/gpuflip/gpuflip.c" \
		-o "$OUT_GPU" -lgbm -lEGL -lGLESv2 -ldrm
	if [ "$STRIP_FLAG" = strip ]; then
		llvm-strip "$OUT_GPU"
	fi
	file "$OUT_GPU"
fi
