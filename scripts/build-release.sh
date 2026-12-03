#!/bin/sh
# Prueba y compila el ejecutable estático en dist/. Solo necesita Docker.
set -eu

cd "$(dirname "$0")/.."
name=ycompres-x86_64-linux
mkdir -p dist

docker run --rm --platform linux/amd64 \
    -v "$PWD:/src:ro" -v "$PWD/dist:/dist" \
    -e NAME="$name" -e OWNER="$(id -u):$(id -g)" \
    rust:1.100-alpine sh -euc '
        apk add -q musl-dev binutils
        mkdir /build
        cd /src
        cp -r Cargo.toml Cargo.lock src tests scripts /build/
        cd /build
        cargo test --locked
        cargo build --release --locked
        bin=target/release/ycompres
        if readelf -ld "$bin" | grep -E "INTERP|NEEDED"; then
            echo "Error: el ejecutable no es estático" >&2
            exit 1
        fi
        install -m 755 "$bin" "/dist/$NAME"
        ./scripts/third-party-licenses.sh > /dist/THIRD-PARTY-LICENSES.txt
        cp "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" /dist/RUST-STD-LICENSES.html
        chown "$OWNER" "/dist/$NAME" /dist/THIRD-PARTY-LICENSES.txt /dist/RUST-STD-LICENSES.html
    '

cd dist
sha256sum "$name" > "$name.sha256"
echo "Listo: dist/$name"
