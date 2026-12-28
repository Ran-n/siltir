/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:08.442597
+ Revised: 	2026/12/28 19:51:06.186664
*/

//! Every text of the game, in every language.
//!
//! A text is a [`Text`], and each language answers for all of them, so a missing translation does
//! not compile.

mod english;
mod galician;

/// A language the game speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Language {
    Galician,
    English,
}

impl Language {
    /// Every language, in the order they are listed.
    pub const ALL: [Self; 2] = [Self::Galician, Self::English];

    /// Its name in itself.
    #[must_use]
    pub const fn own_name(self) -> &'static str {
        match self {
            Self::Galician => "Galego",
            Self::English => "English",
        }
    }

    /// The short code it is saved as.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Galician => "gl",
            Self::English => "en",
        }
    }

    /// The language for a system setting such as `gl-ES`. Anything unknown is English.
    #[must_use]
    pub fn from_code(code: &str) -> Self {
        if code.to_ascii_lowercase().starts_with("gl") { Self::Galician } else { Self::English }
    }

    /// A text in this language.
    #[must_use]
    pub const fn say(self, text: Text) -> &'static str {
        match self {
            Self::Galician => galician::say(text),
            Self::English => english::say(text),
        }
    }
}

/// Something the game can say. Texts with `{…}` have that part filled in by [`fill_in`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Text {
    Spade,
    Rake,
    Hoe,
    WateringCan,
    SeedsOf,
    Wheat,
    Cabbage,
    Pumpkin,
    Duskbell,
    Soil,
    Sand,
    Clay,
    Stone,
    Snow,
    Copper,
    Iron,
    Crystal,
    HelpSpade,
    HelpRake,
    HelpHoe,
    HelpWateringCan,
    HelpSeeds,
    Harvested,
    HarvestedCrossed,
    NoEarth,
    NoSeeds,
    PoorSoil,
    NotTilled,
    NotRipe,
    RipeIn,
    Ripe,
    PressToHarvest,
    Dry,
    TooCold,
    TooHot,
    Day,
    Paused,
    Continue,
    SaveAndLeave,
    Controls,
    GrowingTheWorld,
    Axe,
    HelpAxe,
    Bag,
    HelpBag,
    HelpFind,
    NeedsTurf,
    NoneLeft,
    Chest,
    HelpChest,
    ChestFull,
    Hopper,
    HelpHopper,
    PressToOpen,
    FullBy,
    WoodBlock,
    WoodSlab,
    WoodStairs,
    WoodRoof,
    StoneBlock,
    StoneSlab,
    StoneStairs,
    StoneRoof,
    Fence,
    Door,
    Ladder,
    Torch,
    HelpPiece,
    NoRoom,
    Missing,
    PressToTake,
    PressToSwing,
    Wood,
    Stick,
    Pebble,
    Grass,
    Mushroom,
    Daisy,
    Buttercup,
    Poppy,
    Violet,
    Mallow,
    Rock,
    Oak,
    Cherry,
    Birch,
    Pine,
    Gathered,
    NeedsAxe,
    PressToGather,
    FellWithAxe,
    StrikeToBreak,
    Look,
    FieldOfView,
    GraphicsFull,
    GraphicsFailed,
    GameBroke,
    WorldIsSaved,
    WorldAsLastSaved,
    LogIsAt,
    LookRealistic,
    LookCartoon,
    NewWorld,
    NewWorldName,
    YourWorlds,
    OnDay,
    WorldUnreadable,
    WorldName,
    Seed,
    SeedHelp,
    Create,
    Back,
    Quit,
    PictureSaved,
    SaveFailed,
    LoadFailed,
    WorldTooNew,
    WorldInUse,
    SettingsNotSaved,
    CloseUnsaved,
    PictureFailed,
    About,
    Tagline,
    MadeBy,
    OfBreren,
    SourceCode,
    AllVersions,
    WhatIsNew,
    ReportProblem,
    ThirdPartyLicences,
    NotOpened,
    Updates,
    UpdatesHelp,
    CheckAutomatically,
    CheckNow,
    StopSkipping,
    UpdateAndRestart,
    RestartNow,
    Cancel,
    SkipVersion,
    RemoveOldCopy,
    Hide,
}

impl Text {
    /// Every text, for checks.
    pub const ALL: [Self; 142] = [
        Self::Spade,
        Self::Rake,
        Self::Hoe,
        Self::WateringCan,
        Self::SeedsOf,
        Self::Wheat,
        Self::Cabbage,
        Self::Pumpkin,
        Self::Duskbell,
        Self::Soil,
        Self::Sand,
        Self::Clay,
        Self::Stone,
        Self::Snow,
        Self::Copper,
        Self::Iron,
        Self::Crystal,
        Self::HelpSpade,
        Self::HelpRake,
        Self::HelpHoe,
        Self::HelpWateringCan,
        Self::HelpSeeds,
        Self::Harvested,
        Self::HarvestedCrossed,
        Self::NoEarth,
        Self::NoSeeds,
        Self::PoorSoil,
        Self::NotTilled,
        Self::NotRipe,
        Self::RipeIn,
        Self::Ripe,
        Self::PressToHarvest,
        Self::Dry,
        Self::TooCold,
        Self::TooHot,
        Self::Day,
        Self::Paused,
        Self::Continue,
        Self::SaveAndLeave,
        Self::Controls,
        Self::GrowingTheWorld,
        Self::Axe,
        Self::HelpAxe,
        Self::Bag,
        Self::HelpBag,
        Self::HelpFind,
        Self::NeedsTurf,
        Self::NoneLeft,
        Self::Chest,
        Self::HelpChest,
        Self::ChestFull,
        Self::Hopper,
        Self::HelpHopper,
        Self::PressToOpen,
        Self::FullBy,
        Self::WoodBlock,
        Self::WoodSlab,
        Self::WoodStairs,
        Self::WoodRoof,
        Self::StoneBlock,
        Self::StoneSlab,
        Self::StoneStairs,
        Self::StoneRoof,
        Self::Fence,
        Self::Door,
        Self::Ladder,
        Self::Torch,
        Self::HelpPiece,
        Self::NoRoom,
        Self::Missing,
        Self::PressToTake,
        Self::PressToSwing,
        Self::Wood,
        Self::Stick,
        Self::Pebble,
        Self::Grass,
        Self::Mushroom,
        Self::Daisy,
        Self::Buttercup,
        Self::Poppy,
        Self::Violet,
        Self::Mallow,
        Self::Rock,
        Self::Oak,
        Self::Cherry,
        Self::Birch,
        Self::Pine,
        Self::Gathered,
        Self::NeedsAxe,
        Self::PressToGather,
        Self::FellWithAxe,
        Self::StrikeToBreak,
        Self::Look,
        Self::FieldOfView,
        Self::GraphicsFull,
        Self::GraphicsFailed,
        Self::GameBroke,
        Self::WorldIsSaved,
        Self::WorldAsLastSaved,
        Self::LogIsAt,
        Self::LookRealistic,
        Self::LookCartoon,
        Self::NewWorld,
        Self::NewWorldName,
        Self::YourWorlds,
        Self::OnDay,
        Self::WorldUnreadable,
        Self::WorldName,
        Self::Seed,
        Self::SeedHelp,
        Self::Create,
        Self::Back,
        Self::Quit,
        Self::PictureSaved,
        Self::SaveFailed,
        Self::LoadFailed,
        Self::WorldTooNew,
        Self::WorldInUse,
        Self::SettingsNotSaved,
        Self::CloseUnsaved,
        Self::PictureFailed,
        Self::About,
        Self::Tagline,
        Self::MadeBy,
        Self::OfBreren,
        Self::SourceCode,
        Self::AllVersions,
        Self::WhatIsNew,
        Self::ReportProblem,
        Self::ThirdPartyLicences,
        Self::NotOpened,
        Self::Updates,
        Self::UpdatesHelp,
        Self::CheckAutomatically,
        Self::CheckNow,
        Self::StopSkipping,
        Self::UpdateAndRestart,
        Self::RestartNow,
        Self::Cancel,
        Self::SkipVersion,
        Self::RemoveOldCopy,
        Self::Hide,
    ];
}

/// Puts values into the `{…}` parts of a text, in order.
#[must_use]
pub fn fill_in(text: &str, values: &[&str]) -> String {
    let mut values = values.iter();
    let mut filled = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        filled.push_str(before);
        filled.push_str(values.next().copied().unwrap_or_default());
        rest = after.split_once('}').map_or("", |(_, after)| after);
    }
    filled.push_str(rest);
    filled
}
