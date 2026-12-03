//! Pruebas del ejecutable, sin terminal interactiva.

use std::process::{Command, Output};

fn ycompres(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ycompres"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn sin_argumentos_muestra_la_version_instalada() {
    let output = ycompres(&[]);

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        concat!(
            "ycompres ",
            env!("CARGO_PKG_VERSION"),
            " instalado correctamente\n"
        )
    );
}

#[test]
fn version_coincide_con_cargo_toml() {
    let output = ycompres(&["--version"]);

    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        concat!("ycompres ", env!("CARGO_PKG_VERSION"), "\n")
    );
}

#[test]
fn un_argumento_desconocido_sale_con_codigo_2() {
    let output = ycompres(&["--foo"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8(output.stderr).unwrap().contains("--foo"));
}
