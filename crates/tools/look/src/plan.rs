/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:16.439640
+ Revised: 	2026/12/28 20:45:43.687532
*/

//! What to take pictures of.

use serde::Deserialize;
use siltir_realm::Find;
use std::path::{Path, PathBuf};

/// A list of scenes, in one world or on the start screen.
#[derive(Clone, Debug, Deserialize)]
pub struct Plan {
    /// The seed of the world. Without one the scenes are of the start screen.
    #[serde(default)]
    pub seed: Option<u64>,
    #[serde(default = "wide")]
    pub width: u32,
    #[serde(default = "high")]
    pub height: u32,
    /// Draws into a real window, which holds the game to the pace of the screen as it does for a player.
    /// Without one, a card that is too slow lets frames pile up in memory.
    #[serde(default)]
    pub window: bool,
    pub scenes: Vec<Scene>,
}

const fn wide() -> u32 {
    1920
}

const fn high() -> u32 {
    1080
}

/// Something to say about updates.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum News {
    Offer,
    Download,
    Problem,
}

/// Where the licence stands.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Licence {
    Active,
    Soon,
    Failed,
    // From here on there is none, and the screen that asks for a key is shown.
    Ask,
    Busy,
    Invalid,
    Elsewhere,
    Revoked,
    Ended,
    Withdrawn,
    Check,
    Wait,
    Unreachable,
    Unconfirmed,
    Unsaved,
    /// A trial that could not begin.
    Offline,
    /// The first moment of a trial.
    Starting,
    Virtual,
    /// The trial ended.
    Over,
    // From here on the trial runs.
    Trial,
    /// Its last minutes, which are announced.
    Last,
    /// The screen that asks for a key, opened during it.
    Enter,
}

/// One picture.
#[expect(clippy::struct_excessive_bools, reason = "each is one switch in a plan file")]
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Scene {
    /// Where the picture goes.
    pub file: PathBuf,
    /// Metres east and south of the starting place.
    pub at: [f32; 2],
    /// Metres above the ground, for views from the air.
    pub lift: f32,
    /// Where to look: a turn to the left and a tilt up, in degrees.
    pub turn: f32,
    pub tilt: f32,
    /// The hour of the day.
    pub hour: Option<f32>,
    pub from_behind: bool,
    /// Looks the player in the face, as the third view of F5 does.
    pub from_front: bool,
    pub crouch: bool,
    /// In degrees.
    pub field_of_view: Option<u8>,
    /// Looks at the farmer from this many degrees round, instead of at the world.
    pub portrait: Option<f32>,
    pub language: Option<String>,
    /// `realistic` or `cartoon`. It stays for the scenes after it.
    pub look: Option<String>,
    /// Shows the form for a new world, on the start screen.
    pub form: bool,
    pub light: bool,
    /// Opens the page about the game.
    pub about: bool,
    /// What the strip about updates says.
    pub news: Option<News>,
    /// Where the licence stands. Without it nothing is said about one.
    pub licence: Option<Licence>,
    pub paused: bool,
    /// Opens the bag, with some of everything in it.
    pub bag: bool,
    /// Puts one of everything small on the ground in front of the player.
    pub lay: bool,
    /// Builds a small house in front of the player.
    pub house: bool,
    /// Opens the chest of that house. It needs `bag` as well.
    pub chest: bool,
    /// Lets one of everything lie loose in front of the player.
    pub loose: bool,
    /// Builds a roof that everything thrown on it rolls down, into a hopper over a chest.
    pub chute: bool,
    /// A piece to hold, by its number in the bag from 1.
    pub piece: Option<usize>,
    /// Something found to hold, by its name in a save.
    pub hold: Option<Find>,
    /// The number of the tool in hand, from 1.
    pub tool: Option<usize>,
    /// Plants a field in front of the player.
    pub field: bool,
    /// Puts three sheep beside the farmer.
    pub sheep: bool,
    /// Digs a hole and heaps the earth beside it.
    pub dig: bool,
    /// Walks forward meanwhile, for measuring speed on the move.
    pub walk: bool,
    /// Hides everything flat, for pictures of the world alone.
    pub bare: bool,
    /// Seconds to wait before the picture.
    pub wait: f32,
}

impl Plan {
    /// Reads a plan from a file.
    pub fn read(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))
    }
}
