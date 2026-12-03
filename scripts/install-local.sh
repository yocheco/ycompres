#!/bin/sh
# Compila el código actual y lo instala en ~/.local/bin, sin publicarlo.
#   YCOMPRES_BIN_DIR=/ruta   cambia la carpeta de instalación
set -eu

bin_dir=${YCOMPRES_BIN_DIR:-$HOME/.local/bin}
root=$(cd "$(dirname "$0")/.." && pwd)

cargo build --release --locked --manifest-path "$root/Cargo.toml" --target-dir "$root/target"
mkdir -p "$bin_dir"
install -m 755 "$root/target/release/ycompres" "$bin_dir/ycompres"

echo "Instalado: $("$bin_dir/ycompres" --version) en $bin_dir/ycompres"

found=$(command -v ycompres || true)
if [ "$found" != "$bin_dir/ycompres" ]; then
    echo "Aviso: al escribir ycompres se ejecuta '${found:-nada}'; revisa tu PATH." >&2
fi
