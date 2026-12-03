#!/bin/sh
# Instala ycompres en ~/.local/bin, sin sudo.
#   YCOMPRES_VERSION=0.0.1   instala esa versión; si falta, la última
#   YCOMPRES_BIN_DIR=/ruta   cambia la carpeta de instalación
set -eu

fail() {
    echo "Error: $1" >&2
    exit 1
}

download() {
    if command -v curl >/dev/null 2>&1; then
        curl -fsSL "$1" -o "$2"
    elif command -v wget >/dev/null 2>&1; then
        wget -q "$1" -O "$2"
    else
        fail "se necesita curl o wget"
    fi
}

# Todo va en main para no ejecutar nada si la descarga del script se corta.
main() {
    releases=${YCOMPRES_RELEASES_URL:-https://github.com/yocheco/ycompres/releases}
    bin_dir=${YCOMPRES_BIN_DIR:-$HOME/.local/bin}
    name=ycompres-x86_64-linux

    [ "$(uname -s)" = Linux ] || fail "solo está disponible para Linux"
    case $(uname -m) in
        x86_64 | amd64) ;;
        *) fail "solo está disponible para x86_64, y este equipo es $(uname -m)" ;;
    esac

    if [ -n "${YCOMPRES_VERSION:-}" ]; then
        url=$releases/download/v${YCOMPRES_VERSION#v}
    else
        url=$releases/latest/download
    fi

    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT

    echo "Descargando ycompres..."
    download "$url/$name" "$tmp/$name" || fail "no se pudo descargar $url/$name"
    download "$url/$name.sha256" "$tmp/$name.sha256" || fail "no se pudo descargar el SHA-256"
    (cd "$tmp" && sha256sum -c "$name.sha256" >/dev/null 2>&1) || fail "el SHA-256 no coincide"

    chmod 755 "$tmp/$name"
    mkdir -p "$bin_dir"
    # Copiar y renombrar permite actualizar aunque ycompres esté en uso.
    cp "$tmp/$name" "$bin_dir/.ycompres.new"
    mv -f "$bin_dir/.ycompres.new" "$bin_dir/ycompres"

    echo "Instalado: $("$bin_dir/ycompres" --version) en $bin_dir/ycompres"
    case ":$PATH:" in
        *":$bin_dir:"*) echo "Ejecuta: ycompres" ;;
        *)
            echo "$bin_dir no está en tu PATH. Agrega esta línea a ~/.bashrc o ~/.zshrc:"
            echo "  export PATH=\"$bin_dir:\$PATH\""
            ;;
    esac
}

main
