/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 18:35:19.008592
+ Revised: 	2026/12/28 02:18:23.425143
*/

//! The banner's sentences: a download, its install, the offer and the update made.

use siltir_language::Language;
use siltir_update::Progress;

use super::pick::{fill, pick};
use super::reasons::mebibytes;

/// While the program downloads: a percentage, a size, or nothing when neither is known.
pub fn downloading(language: Language, version: &str, progress: Option<Progress>) -> String {
    let template = pick(language, "Downloading Siltir {version}…", "Descargando Siltir {version}…");
    let line = fill(template, &[("version", version)]);
    match progress {
        None => line,
        Some(Progress::Percent(percent)) => format!("{line} {percent} %"),
        Some(Progress::Bytes(bytes)) => format!("{line} {} MiB", mebibytes(language, bytes)),
    }
}

/// While the verified program is put in place.
pub fn installing(language: Language, version: &str) -> String {
    let template = pick(language, "Installing Siltir {version}…", "Instalando Siltir {version}…");
    fill(template, &[("version", version)])
}

/// Once the update is installed and waits for the restart.
pub fn installed(language: Language, version: &str) -> String {
    let template = pick(
        language,
        "Siltir {version} is installed. It starts when you close Siltir.",
        "Siltir {version} está instalado. Iniciarase cando peches Siltir.",
    );
    fill(template, &[("version", version)])
}

/// Shown once after an update, until its ×.
pub fn updated(language: Language, version: &str) -> String {
    let template =
        pick(language, "Updated to Siltir {version}.", "Actualizado a Siltir {version}.");
    fill(template, &[("version", version)])
}

/// Offering a newer version.
pub fn offer(language: Language, version: &str) -> String {
    let template =
        pick(language, "Siltir {version} is available.", "Xa está dispoñible Siltir {version}.");
    fill(template, &[("version", version)])
}

/// While an old all-users copy of Siltir is still installed beside this one: its icons open it.
pub fn old_copy(language: Language, location: &str) -> String {
    let template = pick(
        language,
        "An old Siltir for all users is still in {location}; its icons open the old version.",
        "Aínda hai unha versión antiga de Siltir para todos os usuarios en {location}; as súas iconas abren a versión antiga.",
    );
    fill(template, &[("location", location)])
}
