# Plan de ycompres: PNG a WebP desde la terminal

Estado: 0.0.3 publicada; 0.0.4 lista sin publicar. Fecha: 2026-12-03.

## Objetivo

Ejecutar `ycompres` en una carpeta, elegir qué PNG comprimir, ajustar la
compresión, elegir el destino y obtener los WebP listos para la web. Los PNG
originales nunca se modifican ni se borran.

Se distribuye como un único ejecutable ya compilado. Quien lo instala no
necesita Rust, compilador de C ni librerías: basta un Linux x86_64 limpio.

## Flujo

```
Selección → Configuración → Destino → Progreso → Resumen y salida
```

`Enter` avanza, `Esc` vuelve al paso anterior (en el primero, sale) y `Ctrl+C`
sale en cualquier momento.

### 1. Selección

Lista los PNG de la carpeta actual, todos marcados.

```
┌ ycompres · 3 de 4 seleccionados ───────────┐
│ > [x] banner.png                    1.2 MB │
│   [x] icono.png                      48 KB │
│   [ ] logo.png                      310 KB │
│   [x] portada.PNG                   2.4 MB │
└ ↑↓ mover · espacio marcar · a todos · Enter┘
```

- Solo la carpeta actual, sin subcarpetas. Acepta `.png` y `.PNG`, en orden alfabético.
- `a` marca todos o, si ya lo están, los desmarca.
- La lista se desplaza si no cabe en pantalla.
- Con cero seleccionados, `Enter` no avanza y muestra un aviso.
- Si no hay PNG, muestra el componente `ErrorMessage` y sale con código 1.

### 2. Configuración

`↑↓` cambia de campo y `←→` cambia el valor.

| Campo | Valor inicial | Rango | Efecto |
|---|---|---|---|
| Modo | Con pérdida | Con pérdida / Sin pérdida | Sin pérdida conserva los píxeles visibles |
| Calidad | 80 | 0–100, de 5 en 5 | Más alta: mejor imagen y, en general, más peso |
| Calidad alpha | 100 | 0–100, de 5 en 5 | Calidad de la transparencia; solo con pérdida |
| Esfuerzo | 4 | 0–6 | Más alto: más lento y, en general, menos peso |

En modo sin pérdida, "Calidad" significa esfuerzo de compresión, no calidad
visual. Por eso ese campo y "Calidad alpha" se deshabilitan en ese modo.

### 3. Destino

- Campo de texto editable con valor inicial `webp`, relativo a la carpeta actual.
- Acepta otra ruta, relativa o absoluta. La carpeta se crea al confirmar.
- `logo.png` se guarda como `logo.webp`.
- Un destino vacío, o que ya existe como archivo, muestra un error y no avanza.
- `~` al principio equivale a la carpeta personal.
- Si ya existen archivos con esos nombres, un popup pregunta qué hacer:
  conservarlos y omitir esos PNG (opción inicial) o reemplazarlos. `Esc` vuelve
  al destino. Cada archivo se reemplaza al terminar su conversión, no antes.

### 4. Progreso

```
┌ Comprimiendo ──────────────────────────────┐
│ ██████████████░░░░░░░░░░░░░░░░  50 %  2/4  │
│ portada.PNG                                │
└────────────────────────────────────────────┘
```

- El porcentaje es de archivos terminados sobre el total.
- La compresión corre en otro hilo para que la pantalla siga respondiendo.
- Si un archivo falla, se registra y se continúa con los demás.
- Cada WebP se escribe en un temporal y luego se renombra, para no dejar
  archivos a medias si se cancela.

### 5. Resumen

El programa sale solo y deja el resumen en el historial de la terminal: peso
antes y después, porcentaje ahorrado por archivo y total, y los errores.

| Código de salida | Significado |
|---|---|
| 0 | Todo se comprimió, o la persona salió antes de empezar |
| 1 | No había PNG o falló algún archivo |
| 2 | Argumentos no válidos |
| 130 | Cancelado con `Ctrl+C` durante la compresión |

## Arquitectura

La lógica queda separada de la terminal para poder probarla sin ella.

```
src/
├── main.rs        argumentos, terminal y código de salida
├── lib.rs         expone los módulos
├── scan.rs        busca los PNG
├── selection.rs   estado de la pantalla de selección
├── settings.rs    configuración, límites y estado de su pantalla
├── destination.rs estado de la pantalla de destino y de su popup
├── output.rs      rutas de destino, colisiones y escritura
├── convert.rs     PNG → WebP
├── job.rs         lote en otro hilo; envía eventos de progreso
├── app.rs         paso entre pantallas: recibe teclas, no dibuja
└── ui/
    ├── components/  Card, ErrorMessage, Stack + Checklist, Field, TextInput, ProgressBar
    └── views.rs     una vista por pantalla
```

`--name`, `--count` y `Greeting` eran de prueba y ya se eliminaron. Quedan
`--help` y `--version`.

### Dependencias

| Crate | Versión | Uso |
|---|---|---|
| `clap`, `ratatui` | ya instaladas | Argumentos e interfaz |
| `webp` | 0.3.1 | Codificador libwebp con calidad, alpha y esfuerzo |
| `image`, solo con `png` | 0.25.10 | Leer PNG |
| `tempfile` | 3.27.0 | Carpetas temporales en pruebas y escritura segura |

Ya se comprobó en un proyecto temporal que `webp` compila en este equipo y
acepta calidad, calidad alpha, modo y esfuerzo. Incluye libwebp en C, que queda
dentro del ejecutable: el compilador de C solo hace falta para compilar.

## Fases con TDD

En cada paso: escribir una prueba que falle, escribir lo mínimo para que pase y
refactorizar. Una fase termina con `cargo fmt --check`, `cargo clippy
--all-targets -- -D warnings` y `cargo test` en verde.

### Fase 0. Compilar, publicar e instalar la 0.0.1

La 0.0.1 solo muestra un mensaje. Sirve para probar el camino completo antes de
agregar funciones.

El ejecutable se compila estático con musl, en un contenedor `rust:1.100-alpine`.
El código va en git y el ejecutable en GitHub Releases del mismo repo público,
con una descarga por versión y otra para la última (`latest`).

- [x] `scripts/build-release.sh` prueba y genera el ejecutable y su `.sha256`; falla si no es estático
- [x] El ejecutable funciona en contenedores limpios: Debian 10, Ubuntu 24.04 y Alpine 3.20
- [x] `install.sh` instala la última versión o una concreta y verifica el SHA-256 (probado con un servidor local)
- [x] `README.md` con instalación, desinstalación y publicación
- [x] `.github/workflows/release.yml` publica al subir una etiqueta `v*` (ejecutado con éxito para `v0.0.1`)
- [x] Crear el repo público `yocheco/ycompres` y subir el código
- [x] Subir la etiqueta `v0.0.1` y comprobar el Release
- [x] Instalar desde GitHub con el comando del README

Al terminar la fase 7 se repiten las pruebas en contenedores limpios con la app
completa, porque entonces el ejecutable ya incluirá libwebp. Un prototipo con
`webp` e `image` compilado así ya funcionó en los tres.

### Fase 1. Buscar PNG (`scan.rs`)

- [x] Una carpeta vacía devuelve una lista vacía
- [x] Encuentra `.png` y `.PNG`, e ignora otras extensiones
- [x] Ignora subcarpetas, incluso una llamada `x.png`
- [x] Devuelve nombre y peso, en orden alfabético
- [x] Una carpeta que no se puede leer devuelve un error

### Fase 2. Convertir un archivo (`settings.rs`, `convert.rs`)

- [x] Los valores iniciales son los de la tabla
- [x] Subir o bajar un valor respeta sus límites
- [x] Un PNG válido produce un WebP con las mismas dimensiones
- [x] Conserva la transparencia
- [x] Sin pérdida conserva los píxeles visibles
- [x] Un PNG dañado devuelve un error, sin `panic`
- [x] Una imagen de más de 16383 px por lado (límite de WebP) devuelve un error claro

### Fase 3. Guardar (`output.rs`)

- [x] `logo.png` se convierte en `webp/logo.webp`
- [x] Crea la carpeta de destino si no existe
- [x] Rechaza un destino vacío o que es un archivo
- [x] Detecta los WebP que se reemplazarían
- [x] Detecta que `a.png` y `a.PNG` generarían el mismo archivo
- [x] Un fallo al escribir no deja archivos a medias

### Fase 4. Procesar el lote (`job.rs`)

- [x] Emite un evento por archivo y uno final
- [x] El progreso va de 0 a 100 %
- [x] Un archivo con error no detiene a los demás
- [x] Cancelar detiene el lote antes del siguiente archivo
- [x] Calcula el ahorro, también cuando el WebP pesa más que el PNG

### Fase 5. Estado de la app (`app.rs`)

- [x] Empieza en Selección con todo marcado
- [x] `espacio` y `a` cambian la selección
- [x] No avanza con cero seleccionados
- [x] `Enter` y `Esc` recorren las pantallas sin perder los valores
- [x] El texto del destino se puede editar, también con tildes
- [x] Pide confirmación antes de reemplazar archivos

### Fase 6. Pantallas (`ui/`)

- [x] `Component::height` recibe el ancho, para que los textos largos salten de línea
- [x] Prueba de dibujo en `Buffer` para cada componente y cada vista
- [x] La lista se desplaza con el cursor
- [x] Una terminal muy pequeña no provoca `panic`

### Fase 7. Integración (`main.rs`)

- [x] Conectar teclado, hilo de compresión y pantallas
- [x] Restaurar la terminal al salir, al fallar y ante un `panic` (el `panic` lo cubre `ratatui::try_init`)
- [x] Sin terminal interactiva (pipe), mostrar un error claro
- [x] Prueba de extremo a extremo en una pseudoterminal (`tests/e2e.rs`)
- [ ] Revisión manual en una terminal real

## Fuera de la primera versión

Linux ARM, macOS, Windows, subcarpetas, JPG, redimensionar, vista previa, modo sin interfaz, recordar la
configuración, compresión en paralelo y APNG (los PNG animados se informan como
error). Tampoco se conservan los metadatos ni el perfil de color; un PNG con un
perfil distinto de sRGB puede cambiar de tono.

## Decisiones tomadas

1. **WebP más pesado que el PNG:** se guarda y se señala en amarillo en el resumen.
2. **Porcentaje de la barra:** es el avance del lote; el ahorro sale en el resumen.
