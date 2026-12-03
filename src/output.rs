//! Rutas de destino, comprobaciones previas y escritura.

use std::{
    collections::HashMap,
    ffi::OsString,
    fs::{self, Permissions},
    io::{self, ErrorKind, Write},
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
};

use crate::scan::PngFile;

/// Ruta del WebP que genera un PNG dentro de `dir`.
pub fn target(dir: &Path, file: &PngFile) -> PathBuf {
    let mut name = file
        .path
        .file_stem()
        .map(OsString::from)
        .unwrap_or_default();
    name.push(".webp");
    dir.join(name)
}

/// Cambia un `~` inicial por la carpeta personal, como hace la shell.
pub fn expand_home(text: &str, home: Option<&Path>) -> PathBuf {
    let path = Path::new(text);
    match (path.strip_prefix("~"), home) {
        (Ok(rest), Some(home)) if rest.as_os_str().is_empty() => home.into(),
        (Ok(rest), Some(home)) => home.join(rest),
        _ => path.into(),
    }
}

/// Comprueba el destino y devuelve los nombres de los WebP que ya existen.
pub fn check(dir: &Path, files: &[&PngFile]) -> Result<Vec<String>, String> {
    // La primera ruta que exista, desde el destino hacia arriba, debe ser carpeta.
    for path in dir.ancestors() {
        match fs::metadata(path) {
            Ok(metadata) if metadata.is_dir() => break,
            Ok(_) => return Err(format!("{} no es una carpeta", path.display())),
            Err(error)
                if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {}
            Err(error) => return Err(format!("No se pudo leer {}: {error}", path.display())),
        }
    }

    let mut sources = HashMap::new();
    let mut existing = Vec::new();
    for file in files {
        let target = target(dir, file);
        let name = target
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        // symlink_metadata también detecta enlaces rotos.
        let exists = fs::symlink_metadata(&target).is_ok();

        if let Some(other) = sources.insert(target, &file.name) {
            return Err(format!(
                "{other} y {} generarían el mismo {name}",
                file.name
            ));
        }
        if exists {
            existing.push(name);
        }
    }
    Ok(existing)
}

/// Guarda `bytes` en `target` sin dejar archivos a medias. Crea la carpeta si falta.
///
/// Devuelve `false` si `target` ya existe y `replace` es falso.
pub fn save(target: &Path, bytes: &[u8], replace: bool) -> io::Result<bool> {
    let dir = target.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;

    // Los temporales son privados por defecto; 666 deja decidir a la umask.
    let mut file = tempfile::Builder::new()
        .prefix(".ycompres-")
        .permissions(Permissions::from_mode(0o666))
        .tempfile_in(dir)?;
    file.write_all(bytes)?;

    if replace {
        file.persist(target)?;
        return Ok(true);
    }
    match file.persist_noclobber(target) {
        Ok(_) => Ok(true),
        Err(error) if error.error.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(error) => Err(error.error),
    }
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    fn png(name: &str) -> PngFile {
        PngFile {
            path: Path::new(".").join(name),
            name: name.into(),
            size: 1,
        }
    }

    #[test]
    fn el_webp_conserva_el_nombre_del_png() {
        let dir = Path::new("webp");
        assert_eq!(target(dir, &png("logo.png")), dir.join("logo.webp"));
        assert_eq!(target(dir, &png("v1.2.PNG")), dir.join("v1.2.webp"));
    }

    #[test]
    fn expand_home_solo_cambia_la_virgulilla_inicial() {
        let home = Some(Path::new("/home/ana"));
        assert_eq!(expand_home("~", home), Path::new("/home/ana"));
        assert_eq!(expand_home("~/web", home), Path::new("/home/ana/web"));
        assert_eq!(expand_home("a/~", home), Path::new("a/~"));
        assert_eq!(expand_home("~ana", home), Path::new("~ana"));
        assert_eq!(expand_home("~/web", None), Path::new("~/web"));
    }

    #[test]
    fn una_carpeta_nueva_no_tiene_conflictos_y_no_se_crea() {
        let root = tempdir().unwrap();
        let dir = root.path().join("a/b");

        assert_eq!(check(&dir, &[&png("a.png")]), Ok(vec![]));
        assert!(!root.path().join("a").exists());
    }

    #[test]
    fn devuelve_solo_los_webp_que_se_reemplazarian() {
        let dir = tempdir().unwrap();
        fs::write(dir.path().join("a.webp"), "").unwrap();
        fs::write(dir.path().join("otro.webp"), "").unwrap();

        assert_eq!(
            check(dir.path(), &[&png("a.png"), &png("b.png")]),
            Ok(vec!["a.webp".into()])
        );
    }

    #[test]
    fn rechaza_un_destino_que_es_un_archivo_o_esta_dentro_de_uno() {
        let root = tempdir().unwrap();
        let file = root.path().join("archivo");
        fs::write(&file, "").unwrap();

        for dir in [file.clone(), file.join("sub")] {
            let error = check(&dir, &[&png("a.png")]).unwrap_err();
            assert!(error.contains("no es una carpeta"), "{error}");
        }
    }

    #[test]
    fn rechaza_dos_png_que_generarian_el_mismo_webp() {
        let dir = tempdir().unwrap();
        let error = check(dir.path(), &[&png("a.PNG"), &png("a.png")]).unwrap_err();

        assert_eq!(error, "a.PNG y a.png generarían el mismo a.webp");
    }

    #[test]
    fn save_crea_la_carpeta_y_respeta_lo_existente() {
        let root = tempdir().unwrap();
        let target = root.path().join("a/b/logo.webp");

        assert!(save(&target, b"uno", false).unwrap());
        assert!(!save(&target, b"dos", false).unwrap());
        assert_eq!(fs::read(&target).unwrap(), b"uno");

        assert!(save(&target, b"dos", true).unwrap());
        assert_eq!(fs::read(&target).unwrap(), b"dos");
        // No quedan temporales.
        assert_eq!(fs::read_dir(target.parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn save_no_deja_temporales_si_falla() {
        let root = tempdir().unwrap();
        let target = root.path().join("logo.webp");
        fs::create_dir(&target).unwrap();

        assert!(save(&target, b"x", true).is_err());
        assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
    }

    #[test]
    fn save_usa_los_permisos_normales_de_un_archivo() {
        let root = tempdir().unwrap();
        let mode = |name: &str| {
            let metadata = fs::metadata(root.path().join(name)).unwrap();
            metadata.permissions().mode()
        };
        fs::write(root.path().join("normal"), "").unwrap();
        save(&root.path().join("a.webp"), b"x", false).unwrap();

        assert_eq!(mode("a.webp"), mode("normal"));
    }
}
