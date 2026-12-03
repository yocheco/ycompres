//! Pruebas del ejecutable, sin terminal interactiva.

use std::{
    fs,
    path::Path,
    process::{Command, Output},
};

use tempfile::tempdir;

fn ycompres(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ycompres"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

fn stderr(output: Output) -> String {
    String::from_utf8(output.stderr).unwrap()
}

#[test]
fn sin_png_muestra_un_error_y_sale_con_codigo_1() {
    let output = ycompres(tempdir().unwrap().path(), &[]);

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(output).contains("No hay archivos PNG en esta carpeta"));
}

#[test]
fn sin_terminal_interactiva_muestra_un_error_y_sale_con_codigo_1() {
    let dir = tempdir().unwrap();
    fs::write(dir.path().join("a.png"), "").unwrap();

    let output = ycompres(dir.path(), &[]);

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(output).contains("necesita una terminal interactiva"));
}

#[test]
fn version_coincide_con_cargo_toml() {
    let output = ycompres(Path::new("."), &["--version"]);

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        concat!("ycompres ", env!("CARGO_PKG_VERSION"), "\n")
    );
}

#[test]
fn un_argumento_desconocido_sale_con_codigo_2() {
    let output = ycompres(Path::new("."), &["--foo"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(stderr(output).contains("--foo"));
}
