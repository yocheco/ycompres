//! Convierte un PNG a WebP en memoria.

use std::{fs::File, io::BufReader, path::Path};

use image::{DynamicImage, ImageDecoder, codecs::png::PngDecoder};
use webp::{Encoder, WebPConfig};

use crate::settings::{Mode, Settings};

/// Máximo de píxeles por lado que admite WebP.
const MAX_SIDE: u32 = 16_383;

/// Sin pérdida, "calidad" es esfuerzo de compresión; 75 es el valor de libwebp.
const LOSSLESS_QUALITY: f32 = 75.0;

pub fn png_to_webp(path: &Path, settings: &Settings) -> Result<Vec<u8>, String> {
    let image = read_png(path)?;
    let (width, height) = (image.width(), image.height());

    let mut config = WebPConfig::new().map_err(|()| "no se pudo iniciar libwebp")?;
    config.method = settings.effort.into();
    match settings.mode {
        Mode::Lossy => {
            config.quality = settings.quality.into();
            config.alpha_quality = settings.alpha_quality.into();
        }
        Mode::Lossless => {
            config.lossless = 1;
            config.quality = LOSSLESS_QUALITY;
        }
    }

    let webp = if image.color().has_alpha() {
        Encoder::from_rgba(&image.into_rgba8(), width, height).encode_advanced(&config)
    } else {
        Encoder::from_rgb(&image.into_rgb8(), width, height).encode_advanced(&config)
    };
    webp.map(|bytes| bytes.to_vec())
        .map_err(|error| format!("falló libwebp: {error:?}"))
}

fn read_png(path: &Path) -> Result<DynamicImage, String> {
    let file = File::open(path).map_err(|error| format!("no se pudo abrir: {error}"))?;
    let invalid = |error| format!("no es un PNG válido: {error}");
    let decoder = PngDecoder::new(BufReader::new(file)).map_err(invalid)?;

    // Se comprueba antes de decodificar para no reservar memoria de más.
    let (width, height) = decoder.dimensions();
    if width.max(height) > MAX_SIDE {
        return Err(format!(
            "mide {width}×{height} px y WebP admite hasta {MAX_SIDE} por lado"
        ));
    }
    if decoder.is_apng().map_err(invalid)? {
        return Err("es un PNG animado, que no se admite".into());
    }
    DynamicImage::from_decoder(decoder).map_err(invalid)
}

#[cfg(test)]
mod tests {
    use std::{fs, path::PathBuf};

    use image::{DynamicImage, GrayImage, Rgba, RgbaImage};
    use tempfile::{TempDir, tempdir};

    use super::*;
    use crate::settings::Mode;

    /// Degradado con transparencia variable.
    fn gradient() -> RgbaImage {
        RgbaImage::from_fn(64, 32, |x, y| {
            Rgba([
                x as u8 * 4,
                y as u8 * 8,
                90,
                if x < 16 { 0 } else { x as u8 * 4 },
            ])
        })
    }

    fn save(image: impl Into<DynamicImage>) -> (TempDir, PathBuf) {
        let dir = tempdir().unwrap();
        let path = dir.path().join("a.png");
        image.into().save(&path).unwrap();
        (dir, path)
    }

    fn lossless() -> Settings {
        Settings {
            mode: Mode::Lossless,
            ..Settings::default()
        }
    }

    #[test]
    fn conserva_las_dimensiones_y_la_transparencia() {
        let (_dir, path) = save(gradient());
        let webp = png_to_webp(&path, &Settings::default()).unwrap();
        let decoded = webp::Decoder::new(&webp).decode().unwrap();

        assert_eq!((decoded.width(), decoded.height()), (64, 32));
        assert!(decoded.is_alpha());
        // Con alpha 100 la transparencia es exacta.
        let alpha: Vec<_> = decoded.chunks(4).map(|pixel| pixel[3]).collect();
        let expected: Vec<_> = gradient().pixels().map(|pixel| pixel[3]).collect();
        assert_eq!(alpha, expected);
    }

    #[test]
    fn sin_perdida_conserva_los_pixeles_visibles() {
        let (_dir, path) = save(gradient());
        let webp = png_to_webp(&path, &lossless()).unwrap();
        let decoded = webp::Decoder::new(&webp).decode().unwrap();

        for (actual, expected) in decoded.chunks(4).zip(gradient().pixels()) {
            if expected[3] > 0 {
                assert_eq!(actual, expected.0);
            }
        }
    }

    #[test]
    fn la_calidad_y_la_calidad_alpha_cambian_el_resultado() {
        let (_dir, path) = save(gradient());
        let size = |quality, alpha_quality| {
            let settings = Settings {
                quality,
                alpha_quality,
                ..Settings::default()
            };
            png_to_webp(&path, &settings).unwrap()
        };

        assert!(size(10, 100).len() < size(100, 100).len());
        assert_ne!(size(80, 100), size(80, 10));
    }

    #[test]
    fn acepta_escala_de_grises_y_16_bits() {
        let gray = GrayImage::from_pixel(8, 8, image::Luma([100]));
        let deep = DynamicImage::ImageRgba8(gradient()).into_rgba16();

        for image in [DynamicImage::from(gray), DynamicImage::from(deep)] {
            let (_dir, path) = save(image);
            png_to_webp(&path, &Settings::default()).unwrap();
        }
    }

    #[test]
    fn un_png_danado_devuelve_un_error() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("a.png");
        fs::write(&path, "no soy un png").unwrap();

        assert!(png_to_webp(&path, &Settings::default()).is_err());
    }

    #[test]
    fn un_png_truncado_devuelve_un_error() {
        let (_dir, path) = save(gradient());
        let bytes = fs::read(&path).unwrap();
        fs::write(&path, &bytes[..bytes.len() / 2]).unwrap();

        assert!(png_to_webp(&path, &Settings::default()).is_err());
    }

    #[test]
    fn una_imagen_demasiado_grande_devuelve_un_error_claro() {
        let (_dir, path) = save(GrayImage::new(MAX_SIDE + 1, 1));
        let error = png_to_webp(&path, &Settings::default()).unwrap_err();

        assert_eq!(error, "mide 16384×1 px y WebP admite hasta 16383 por lado");
    }

    #[test]
    fn un_png_animado_devuelve_un_error() {
        let (_dir, path) = save(gradient());
        let mut bytes = fs::read(&path).unwrap();
        // Inserta un bloque acTL (2 cuadros) después de IHDR, que termina en el byte 33.
        let mut chunk = b"acTL\0\0\0\x02\0\0\0\0".to_vec();
        let crc = crc32(&chunk);
        chunk.splice(0..0, 8u32.to_be_bytes());
        chunk.extend(crc.to_be_bytes());
        bytes.splice(33..33, chunk);
        fs::write(&path, bytes).unwrap();

        let error = png_to_webp(&path, &Settings::default()).unwrap_err();
        assert_eq!(error, "es un PNG animado, que no se admite");
    }

    fn crc32(bytes: &[u8]) -> u32 {
        !bytes.iter().fold(!0, |crc, byte| {
            (0..8).fold(crc ^ u32::from(*byte), |crc, _| {
                (crc >> 1) ^ (0xEDB8_8320 * (crc & 1))
            })
        })
    }
}
