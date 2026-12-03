# ycompres

Comprime imágenes PNG a WebP desde la terminal. Es un único ejecutable para
Linux x86_64, sin dependencias.

> La versión 0.0.2 lista los PNG de la carpeta y permite elegirlos. Todavía no
> los comprime.
> El plan está en [doc/plan.md](doc/plan.md).

## Instalar o actualizar

La última versión:

```bash
curl -fsSL https://raw.githubusercontent.com/yocheco/ycompres/master/install.sh | sh
```

Una versión concreta:

```bash
curl -fsSL https://raw.githubusercontent.com/yocheco/ycompres/master/install.sh | YCOMPRES_VERSION=0.0.2 sh
```

Si no tienes `curl`, usa `wget -qO-` en lugar de `curl -fsSL`. Se instala en
`~/.local/bin`, sin `sudo`.

## Desinstalar

```bash
rm ~/.local/bin/ycompres
```

## Instalar desde el código, sin publicar

Necesita Rust y un compilador de C:

```bash
make install
```

Sin `make`, ejecuta `./scripts/install-local.sh`. Con `make` a secas se listan
los demás comandos.

Para volver a la versión publicada, usa el comando de instalación de arriba.

## Publicar una versión

1. Cambia `version` en `Cargo.toml` y ejecuta `cargo build` para actualizar `Cargo.lock`.
2. Haz commit y sube la etiqueta:

```bash
git tag v0.0.2
git push origin master v0.0.2
```

GitHub Actions prueba, compila y publica el ejecutable en Releases. Para
compilarlo en tu equipo, ejecuta `./scripts/build-release.sh` (necesita Docker).

## Licencia

[MIT](LICENSE). El ejecutable incluye código de terceros; sus licencias se
publican en cada Release, en `THIRD-PARTY-LICENSES.txt` y
`RUST-STD-LICENSES.html`.
