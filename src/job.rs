//! Convierte un lote de PNG e informa de su avance.

use std::{
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};

use crate::{convert, output, scan::PngFile, settings::Settings};

#[derive(Debug)]
pub struct Job {
    pub files: Vec<PngFile>,
    pub settings: Settings,
    pub dir: PathBuf,
    /// Reemplaza los WebP que ya existen; si no, omite esos PNG.
    pub replace: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    /// Guardado, con el peso del WebP en bytes.
    Saved(u64),
    /// El WebP ya existía y se conservó.
    Skipped,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    pub file: PngFile,
    pub status: Status,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Started(String),
    Finished(Report),
    /// No habrá más eventos; el lote terminó o se canceló.
    Done,
}

/// Procesa el lote en el hilo actual. Al cancelar, termina el archivo en curso.
pub fn run(job: &Job, cancelled: &AtomicBool, mut emit: impl FnMut(Event)) {
    for file in &job.files {
        if cancelled.load(Ordering::Relaxed) {
            break;
        }
        emit(Event::Started(file.name.clone()));
        emit(Event::Finished(Report {
            file: file.clone(),
            status: process(job, file).unwrap_or_else(Status::Failed),
        }));
    }
    emit(Event::Done);
}

fn process(job: &Job, file: &PngFile) -> Result<Status, String> {
    let target = output::target(&job.dir, file);
    // Evita convertir para nada; save lo vuelve a comprobar al escribir.
    if !job.replace && target.symlink_metadata().is_ok() {
        return Ok(Status::Skipped);
    }

    let webp = convert::png_to_webp(&file.path, &job.settings)?;
    let saved = output::save(&target, &webp, job.replace)
        .map_err(|error| format!("no se pudo guardar: {error}"))?;
    Ok(if saved {
        Status::Saved(webp.len() as u64)
    } else {
        Status::Skipped
    })
}

/// Avance del lote, construido a partir de los eventos.
#[derive(Debug)]
pub struct Progress {
    pub total: usize,
    pub current: String,
    pub reports: Vec<Report>,
    pub done: bool,
}

impl Progress {
    pub fn new(total: usize) -> Self {
        Self {
            total,
            current: String::new(),
            reports: Vec::new(),
            done: false,
        }
    }

    pub fn apply(&mut self, event: Event) {
        match event {
            Event::Started(name) => self.current = name,
            Event::Finished(report) => self.reports.push(report),
            Event::Done => self.done = true,
        }
    }

    /// Archivos terminados sobre el total, de 0 a 100.
    pub fn percent(&self) -> u16 {
        (self.reports.len() * 100 / self.total.max(1)) as u16
    }

    /// Peso antes y después de los archivos guardados.
    pub fn sizes(&self) -> (u64, u64) {
        self.reports
            .iter()
            .fold((0, 0), |(before, after), report| match report.status {
                Status::Saved(size) => (before + report.file.size, after + size),
                _ => (before, after),
            })
    }

    pub fn has_failures(&self) -> bool {
        self.reports
            .iter()
            .any(|report| matches!(report.status, Status::Failed(_)))
    }
}

#[cfg(test)]
mod tests {
    use std::{fs, sync::atomic::Ordering};

    use image::RgbImage;
    use tempfile::{TempDir, tempdir};

    use super::*;
    use crate::scan::find_pngs;

    /// Carpeta con dos PNG válidos y uno dañado en medio.
    fn job() -> (TempDir, Job) {
        let root = tempdir().unwrap();
        for name in ["a.png", "c.png"] {
            RgbImage::new(32, 32).save(root.path().join(name)).unwrap();
        }
        fs::write(root.path().join("b.png"), "dañado").unwrap();
        let job = Job {
            files: find_pngs(root.path()).unwrap(),
            settings: Settings::default(),
            dir: root.path().join("webp"),
            replace: false,
        };
        (root, job)
    }

    fn progress(job: &Job) -> Progress {
        let mut progress = Progress::new(job.files.len());
        run(job, &AtomicBool::new(false), |event| progress.apply(event));
        progress
    }

    #[test]
    fn un_archivo_con_error_no_detiene_a_los_demas() {
        let (_root, job) = job();
        let progress = progress(&job);

        assert!(progress.done);
        assert!(progress.has_failures());
        assert!(matches!(progress.reports[0].status, Status::Saved(_)));
        assert!(matches!(progress.reports[1].status, Status::Failed(_)));
        assert!(matches!(progress.reports[2].status, Status::Saved(_)));

        let mut names: Vec<_> = fs::read_dir(&job.dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        names.sort();
        assert_eq!(names, ["a.webp", "c.webp"]);
    }

    #[test]
    fn no_modifica_los_png() {
        let (root, job) = job();
        let before = fs::read(root.path().join("a.png")).unwrap();
        progress(&job);

        assert_eq!(fs::read(root.path().join("a.png")).unwrap(), before);
    }

    #[test]
    fn emite_el_inicio_y_el_fin_de_cada_archivo_y_uno_final() {
        let (_root, job) = job();
        let mut events = Vec::new();
        run(&job, &AtomicBool::new(false), |event| events.push(event));

        assert_eq!(events.len(), 7);
        assert_eq!(events[0], Event::Started("a.png".into()));
        assert!(matches!(events[1], Event::Finished(_)));
        assert_eq!(events[6], Event::Done);
    }

    #[test]
    fn conserva_o_reemplaza_los_webp_que_ya_existen() {
        let (_root, mut job) = job();
        fs::create_dir(&job.dir).unwrap();
        let existing = job.dir.join("a.webp");
        fs::write(&existing, "anterior").unwrap();

        assert_eq!(progress(&job).reports[0].status, Status::Skipped);
        assert_eq!(fs::read(&existing).unwrap(), b"anterior");

        job.replace = true;
        assert!(matches!(progress(&job).reports[0].status, Status::Saved(_)));
        assert_ne!(fs::read(&existing).unwrap(), b"anterior");
    }

    #[test]
    fn si_falla_la_conversion_no_borra_el_webp_anterior() {
        let (_root, mut job) = job();
        job.replace = true;
        fs::create_dir(&job.dir).unwrap();
        fs::write(job.dir.join("b.webp"), "anterior").unwrap();
        progress(&job);

        assert_eq!(fs::read(job.dir.join("b.webp")).unwrap(), b"anterior");
    }

    #[test]
    fn cancelar_detiene_el_lote_antes_del_siguiente_archivo() {
        let (_root, job) = job();
        let cancelled = AtomicBool::new(false);
        let mut progress = Progress::new(3);
        run(&job, &cancelled, |event| {
            cancelled.store(true, Ordering::Relaxed);
            progress.apply(event);
        });

        assert_eq!(progress.reports.len(), 1);
        assert!(progress.done);
    }

    fn finished(size: u64, status: Status) -> Event {
        Event::Finished(Report {
            file: PngFile {
                path: "a.png".into(),
                name: "a.png".into(),
                size,
            },
            status,
        })
    }

    #[test]
    fn el_porcentaje_va_de_0_a_100() {
        let mut progress = Progress::new(3);
        let mut percents = vec![progress.percent()];
        for _ in 0..3 {
            progress.apply(finished(1, Status::Skipped));
            percents.push(progress.percent());
        }
        assert_eq!(percents, [0, 33, 66, 100]);
    }

    #[test]
    fn los_pesos_solo_cuentan_lo_guardado() {
        let mut progress = Progress::new(3);
        progress.apply(finished(100, Status::Saved(30)));
        progress.apply(finished(10, Status::Saved(20)));
        progress.apply(finished(500, Status::Skipped));
        assert!(!progress.has_failures());

        progress.apply(finished(500, Status::Failed("x".into())));
        assert_eq!(progress.sizes(), (110, 50));
    }
}
