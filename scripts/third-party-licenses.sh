#!/bin/sh
# Escribe en stdout las licencias de los crates incluidos en el ejecutable.
# Lo usa build-release.sh dentro del contenedor.
set -eu

tree=$(mktemp)
cargo tree --locked --target x86_64-unknown-linux-musl -e normal,no-proc-macro \
    --prefix none --no-dedupe -f '{p}|{l}|{r}' | sort -u >"$tree"

echo "ycompres incluye código de los siguientes proyectos."

while IFS='|' read -r package license repo; do
    name=${package%% *}
    version=${package#* v}
    version=${version%% *}
    [ "$name" = ycompres ] && continue

    echo
    echo "================================================================"
    echo "$name $version"
    echo "Licencia: $license"
    echo "Código: $repo"
    echo "================================================================"

    set -- "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/"$name-$version"
    [ -d "$1" ] || { echo "Error: falta el código de $name $version" >&2; exit 1; }

    files=$(find "$1" -maxdepth 2 -type f \( -iname 'licen[sc]e*' -o -iname 'copying*' \
        -o -iname 'patents*' -o -iname 'notice*' -o -iname 'copyright*' \) | sort)
    if [ -z "$files" ]; then
        echo "Aviso: $name $version ($license) no trae archivo de licencia" >&2
        continue
    fi
    echo "$files" | while read -r file; do
        echo
        cat "$file"
        echo
    done
done <"$tree"
rm -f "$tree"
