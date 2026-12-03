//! Busca los PNG de una carpeta.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PngFile {
    pub path: PathBuf,
    /// Nombre para mostrar; si no es UTF-8 válido, es aproximado.
    pub name: String,
    /// Peso en bytes.
    pub size: u64,
}

/// PNG que están directamente en `dir`, en orden alfabético.
pub fn find_pngs(dir: &Path) -> io::Result<Vec<PngFile>> {
    let mut files = Vec::new();

    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        let is_png = path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("png"));
        if !is_png {
            continue;
        }
        // Sigue los enlaces; los rotos o ilegibles se omiten.
        let Ok(metadata) = fs::metadata(&path) else {
            continue;
        };
        if metadata.is_file() {
            let name = path.file_name().unwrap_or_default();
            files.push(PngFile {
                name: name.to_string_lossy().into_owned(),
                size: metadata.len(),
                path,
            });
        }
    }

    // El nombre exacto desempata "a.png" y "A.png".
    files.sort_by_cached_key(|file| (file.name.to_lowercase(), file.name.clone()));
    Ok(files)
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    fn names(dir: &Path) -> Vec<String> {
        let files = find_pngs(dir).unwrap();
        files.into_iter().map(|file| file.name).collect()
    }

    #[test]
    fn una_carpeta_vacia_devuelve_una_lista_vacia() {
        assert!(names(tempdir().unwrap().path()).is_empty());
    }

    #[test]
    fn encuentra_png_sin_distinguir_mayusculas_e_ignora_el_resto() {
        let dir = tempdir().unwrap();
        for name in [
            "b.PNG",
            "a.png",
            "C.png",
            "foto.jpg",
            "png",
            ".png",
            "a.png.txt",
        ] {
            fs::write(dir.path().join(name), "").unwrap();
        }

        assert_eq!(names(dir.path()), ["a.png", "b.PNG", "C.png"]);
    }

    #[test]
    fn ignora_las_subcarpetas_y_su_contenido() {
        let dir = tempdir().unwrap();
        let sub = dir.path().join("x.png");
        fs::create_dir(&sub).unwrap();
        fs::write(sub.join("dentro.png"), "").unwrap();

        assert!(names(dir.path()).is_empty());
    }

    #[test]
    fn devuelve_la_ruta_y_el_peso() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("logo.png");
        fs::write(&path, [0; 42]).unwrap();

        let expected = PngFile {
            path,
            name: "logo.png".into(),
            size: 42,
        };
        assert_eq!(find_pngs(dir.path()).unwrap(), [expected]);
    }

    #[cfg(unix)]
    #[test]
    fn un_enlace_roto_no_impide_listar_los_demas() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("a.png"), "").unwrap();
        std::os::unix::fs::symlink("no-existe", dir.path().join("roto.png")).unwrap();

        assert_eq!(names(dir.path()), ["a.png"]);
    }

    #[test]
    fn una_carpeta_que_no_existe_devuelve_un_error() {
        let dir = tempdir().unwrap();

        assert!(find_pngs(&dir.path().join("no-existe")).is_err());
    }
}
