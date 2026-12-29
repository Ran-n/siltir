/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 15:46:01.975717
+ Revised: 	2026/12/29 11:13:03.094484
*/

//! The log file beside the worlds, so that a crash can be explained afterwards. It never leaves the computer.

use bevy::log::BoxedLayer;
use bevy::log::tracing_subscriber::{Layer, fmt};
use bevy::prelude::*;
use siltir_storage::Storage;
use siltir_ui_shared::Stage;
use std::fs::File;
use std::io::{self, Write};
use std::panic;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const NOW: &str = "siltir.log";
const BEFORE: &str = "siltir-before.log";
/// One error in every frame must not fill the disk.
const MOST: usize = 5_000_000;

/// Where the log of this run is.
#[must_use]
pub fn place(storage: &Storage) -> PathBuf {
    storage.folder().join(NOW)
}

/// The part of the log that goes to the file. The log of the run before is kept beside it.
pub fn layer(_: &mut App) -> Option<BoxedLayer> {
    let folder = Storage::of_this_user()?;
    match Page::fresh(folder.folder()) {
        Ok(page) => Some(fmt::layer().with_ansi(false).with_writer(Mutex::new(page)).boxed()),
        Err(error) => {
            eprintln!("there is no log file: {error}");
            None
        }
    }
}

/// Writes what a panic says into the log too.
pub fn note_panics() {
    let before = panic::take_hook();
    panic::set_hook(Box::new(move |told| {
        error!("{told}");
        before(told);
    }));
}

/// The folder of the person signed in, as it is written in texts and in quoted ones. It has their name in it.
fn own_folder() -> Vec<String> {
    let folder = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME"));
    let folder = folder.unwrap_or_default();
    if folder.is_empty() { Vec::new() } else { vec![folder.replace('\\', "\\\\"), folder] }
}

/// A file that stops growing at `MOST` bytes, and that names nobody.
struct Page {
    file: File,
    left: usize,
    hidden: Vec<String>,
}

impl Page {
    fn fresh(folder: &Path) -> io::Result<Self> {
        std::fs::create_dir_all(folder)?;
        let now = folder.join(NOW);
        if now.exists() {
            std::fs::rename(&now, folder.join(BEFORE))?;
        }
        Ok(Self { file: File::create(now)?, left: MOST, hidden: own_folder() })
    }
}

impl Write for Page {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.left >= bytes.len() {
            self.left -= bytes.len();
            let mut text = String::from_utf8_lossy(bytes).into_owned();
            for folder in &self.hidden {
                text = text.replace(folder, "~");
            }
            self.file.write_all(text.as_bytes())?;
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

/// Seconds between two lines about how the game is doing.
const OFTEN: f32 = 60.0;

/// Tells the log now and then how fast the game runs and how much it holds.
pub fn take_stock(
    (time, stage): (Res<Time<Real>>, Res<State<Stage>>),
    held: (Res<Assets<Mesh>>, Res<Assets<Image>>, Query<Entity>),
    mut since: Local<(f32, u32)>,
) {
    since.0 += time.delta_secs();
    since.1 += 1;
    if since.0 < OFTEN {
        return;
    }
    let (meshes, images, things) = (held.0.len(), held.1.len(), held.2.iter().count());
    let speed = f64::from(since.1) / f64::from(since.0);
    info!(
        "{:?}: {speed:.0} frames a second, {meshes} meshes, {images} images, {things} things",
        stage.get()
    );
    *since = (0.0, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_log_keeps_the_one_before_and_never_grows_without_end() {
        let folder = tempfile::tempdir().expect("a folder");
        let read = |name| std::fs::read_to_string(folder.path().join(name)).expect("it is there");
        Page::fresh(folder.path()).expect("it opens").write_all(b"first").expect("it writes");
        let mut page = Page::fresh(folder.path()).expect("it opens");
        page.left = 6;
        page.write_all(b"second").expect("it writes");
        page.write_all(b"more").expect("what is too much is left out");
        assert_eq!((read(BEFORE), read(NOW)), ("first".into(), "second".into()));
    }

    #[test]
    fn the_log_never_names_the_person_at_the_computer() {
        let folder = tempfile::tempdir().expect("a folder");
        let mut page = Page::fresh(folder.path()).expect("it opens");
        let mine = own_folder().pop().expect("everyone has a folder");
        let line = format!("{mine}/worlds and {:?}", Path::new(&mine).join("x"));
        page.write_all(line.as_bytes()).expect("it writes");
        let written = std::fs::read_to_string(folder.path().join(NOW)).expect("it is there");
        assert!(written.starts_with("~/worlds and \"~"), "{written}");
    }
}
