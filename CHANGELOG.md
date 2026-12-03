# Changelog

Todos los cambios notables de este proyecto se documentarán aquí.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/) y
el proyecto usa [versionado semántico](https://semver.org/lang/es/).

## [0.0.4] - 2026-12-03

### Added
- **2026-12-03**: `CHANGELOG.md` con el historial de versiones
- **2026-12-03**: Pruebas de extremo a extremo en una pseudoterminal (`tests/e2e.rs`): comprimir, salir con `Esc` y las dos opciones del aviso
- **2026-12-03**: Pruebas de dibujo para todos los componentes

### Changed
- **2026-12-03**: Los textos largos, como los errores, saltan de línea en vez de cortarse; `Component::height` recibe el ancho
- **2026-12-03**: Versión 0.0.4 en `Cargo.toml`

---

## [0.0.3] - 2026-12-03

### Added
- **2026-12-03**: Conversión de PNG a WebP con libwebp incluida en el ejecutable
- **2026-12-03**: Pantalla de configuración: modo con o sin pérdida, calidad, calidad alpha y esfuerzo
- **2026-12-03**: Pantalla de destino editable, por defecto `webp`; admite `~` y se crea si no existe
- **2026-12-03**: Aviso para conservar o reemplazar los WebP que ya existen; empieza en conservar
- **2026-12-03**: Barra de progreso y cancelación con `Ctrl+C`, que termina el archivo en curso
- **2026-12-03**: Resumen con el peso antes y después, el ahorro por archivo y en total, y los errores
- **2026-12-03**: Códigos de salida: 1 si falla algún archivo y 130 si se cancela
- **2026-12-03**: `make install` y `scripts/install-local.sh` para instalar sin publicar

### Changed
- **2026-12-03**: Cada WebP se escribe en un temporal y se renombra, para no dejar archivos a medias

### Fixed
- **2026-12-03**: Los avisos de licencias de terceros ahora incluyen el de libwebp

## [0.0.2] - 2026-12-03

### Added
- **2026-12-03**: Pantalla de selección con los PNG de la carpeta, todos marcados
- **2026-12-03**: Error claro si no hay PNG o si no hay terminal interactiva

### Removed
- **2026-12-03**: Mensaje de bienvenida de la 0.0.1

## [0.0.1] - 2026-12-03

### Added
- **2026-12-03**: Ejecutable estático para Linux x86_64, sin dependencias
- **2026-12-03**: Instalador `install.sh` con verificación SHA-256, sin `sudo`
- **2026-12-03**: Publicación automática en GitHub Releases al subir una etiqueta `v*`
- **2026-12-03**: Licencia MIT y avisos de licencias de terceros en cada Release

[Unreleased]: https://github.com/yocheco/ycompres/compare/v0.0.3...HEAD
[0.0.3]: https://github.com/yocheco/ycompres/compare/v0.0.2...v0.0.3
[0.0.2]: https://github.com/yocheco/ycompres/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/yocheco/ycompres/releases/tag/v0.0.1
