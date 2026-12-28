/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:08.154122
+ Revised: 	2026/12/28 22:23:39.765167
*/

//! The English texts.

use crate::Text;

pub const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

#[expect(clippy::too_many_lines, reason = "one line for each text, and nothing else")]
pub const fn say(text: Text) -> &'static str {
    match text {
        Text::Spade => "Spade",
        Text::Rake => "Rake",
        Text::Hoe => "Hoe",
        Text::WateringCan => "Watering can",
        Text::SeedsOf => "{crop} seeds",
        Text::Wheat => "Wheat",
        Text::Cabbage => "Cabbage",
        Text::Pumpkin => "Pumpkin",
        Text::Duskbell => "Duskbell",
        Text::Soil => "Earth",
        Text::Sand => "Sand",
        Text::Clay => "Clay",
        Text::Stone => "Stone",
        Text::Snow => "Snow",
        Text::Copper => "Copper ore",
        Text::Iron => "Iron ore",
        Text::Crystal => "Crystal",
        Text::HelpSpade => {
            "Left button digs, right button puts down, middle button picks the ground you look at"
        }
        Text::HelpRake => "Hold the right button to make the ground level with your feet",
        Text::HelpHoe => "Right button turns the ground into a field",
        Text::HelpWateringCan => "Right button waters a field",
        Text::HelpSeeds => "Right button sows",
        Text::Harvested => "Harvested: {amount} {crop}",
        Text::HarvestedCrossed => {
            "Harvested: {amount} {crop}. Its seeds are crossed with the plant beside it"
        }
        Text::NoEarth => "You need a whole earth to put down. Dig some first",
        Text::NoSeeds => "You have no {crop} seeds left. Harvest some to get more",
        Text::PoorSoil => "Nothing would grow here. Try flat grass or earth",
        Text::NotTilled => "Turn the ground with the hoe first",
        Text::NotRipe => "It is not ripe yet",
        Text::RipeIn => "{crop}, {part} % grown",
        Text::Ripe => "{crop}, ripe",
        Text::PressToHarvest => "Left button harvests",
        Text::Dry => "Dry soil: water it and it grows faster",
        Text::TooCold => "Too cold for it: it grows slowly or not at all",
        Text::TooHot => "Too hot for it: it grows slowly or not at all",
        Text::Day => "Day {day}, {time}, {degrees} °C",
        Text::Paused => "Paused",
        Text::Continue => "Continue",
        Text::SaveAndLeave => "Save and leave",
        Text::Controls => {
            "WASD to walk, Ctrl or W twice to run, Shift to crouch, Space to jump\n1 to 9 or the wheel to choose a tool\nLeft button digs, breaks, picks and harvests; right button uses what you hold; middle button picks what you look at\nQ throws what you hold, Ctrl and Q all of it; walk over things on the ground to pick them up\nE for the bag, F5 to change the view, F1 to hide the texts, F2 for a picture, F11 for full screen, Esc to pause"
        }
        Text::GrowingTheWorld => "Growing the world…",
        Text::Axe => "Axe",
        Text::HelpAxe => "Hold the left button on a tree to fell it",
        Text::Bag => "Bag",
        Text::HelpBag => {
            "Click a thing to put it in the chosen place, or point at it and press 1 to 9. E closes the bag"
        }
        Text::HelpFind => "Right button puts it down",
        Text::NeedsTurf => "It only lives where grass grows",
        Text::NoneLeft => "You have none left: {name}",
        Text::WoodBlock => "Wooden block",
        Text::WoodSlab => "Wooden slab",
        Text::WoodStairs => "Wooden stairs",
        Text::WoodRoof => "Shingle roof",
        Text::StoneBlock => "Stone block",
        Text::StoneSlab => "Stone slab",
        Text::StoneStairs => "Stone stairs",
        Text::StoneRoof => "Slate roof",
        Text::Fence => "Fence",
        Text::Door => "Door",
        Text::Ladder => "Ladder",
        Text::Torch => "Torch",
        Text::HelpPiece => "Right button builds it, left button takes a piece back",
        Text::NoRoom => "Something is in the way",
        Text::Missing => "You need this first: {amount} {name}",
        Text::PressToTake => "Left button takes it back",
        Text::PressToSwing => "Right button opens and closes it",
        Text::Chest => "Chest",
        Text::HelpChest => {
            "Click a thing to move all of it, or hold Shift to move one. Q throws it out, and E closes this"
        }
        Text::ChestFull => "There is no more room in it",
        Text::Hopper => "Hopper",
        Text::HelpHopper => {
            "Over a chest, it puts away what falls in. Under a chest, it empties it bit by bit"
        }
        Text::PressToOpen => "Right button opens it",
        Text::FullBy => "{things} of {room}",
        Text::Wood => "Wood",
        Text::Stick => "Stick",
        Text::Pebble => "Pebble",
        Text::Grass => "Tall grass",
        Text::Mushroom => "Mushroom",
        Text::Daisy => "Daisy",
        Text::Buttercup => "Buttercup",
        Text::Poppy => "Poppy",
        Text::Violet => "Violet",
        Text::Mallow => "Mallow",
        Text::Rock => "Rock",
        Text::Oak => "Oak",
        Text::Cherry => "Cherry tree",
        Text::Birch => "Birch",
        Text::Pine => "Pine",
        Text::Gathered => "Gathered: {amount} {name}",
        Text::NeedsAxe => "A tree only falls to the axe",
        Text::PressToGather => "Left button picks it up",
        Text::FellWithAxe => "Fell it with the axe",
        Text::StrikeToBreak => "Hold the left button to break it",
        Text::GraphicsFull => {
            "The graphics card ran out of memory, so Siltir had to close. Close other programs that use it, or make the game's window smaller, before you open it again."
        }
        Text::GraphicsFailed => {
            "Something went wrong with the graphics, so Siltir had to close. If it happens again, close other programs that use the graphics card, and update its driver."
        }
        Text::GameBroke => "Something went wrong, so Siltir had to close.",
        Text::WorldIsSaved => "Your world is saved.",
        Text::WorldAsLastSaved => "Your worlds are as they were when they were last saved.",
        Text::LogIsAt => "The details are in {path}",
        Text::FieldOfView => "Field of view",
        Text::Look => "Look",
        Text::LookRealistic => "Realistic",
        Text::LookCartoon => "Cartoon",
        Text::NewWorld => "Create a new world",
        Text::NewWorldName => "My world",
        Text::YourWorlds => "Your worlds",
        Text::OnDay => "Day {day}",
        Text::WorldUnreadable => "This world could not be read. It was left as it is",
        Text::WorldName => "Name",
        Text::Seed => "Seed",
        Text::SeedHelp => {
            "The same number or words always give the same land. Leave it empty for a surprise"
        }
        Text::Create => "Create",
        Text::Back => "Back",
        Text::Quit => "Quit",
        Text::PictureSaved => "Picture saved",
        Text::SaveFailed => "The world could not be saved. Check that the disk has room",
        Text::LoadFailed => "The saved world could not be read. It was left as it is",
        Text::WorldInUse => "This world is already open in another Siltir",
        Text::SettingsNotSaved => {
            "Your choice could not be saved. It holds until you close the game"
        }
        Text::CloseUnsaved => {
            "The world could not be saved. Make room on the disk, or close the game again to leave without saving"
        }
        Text::PictureFailed => "The picture could not be saved. Check that the disk has room",
        Text::WorldTooNew => {
            "A newer version of Siltir made this world. Update the game to open it"
        }
        Text::About => "About Siltir",
        Text::Tagline => "A sandbox on endless land you can dig, build on and set to work",
        Text::MadeBy => "By {author} · {contact}",
        Text::OfBreren => "A game by Breren",
        Text::SourceCode => "Source code",
        Text::AllVersions => "All versions",
        Text::WhatIsNew => "What's new",
        Text::ReportProblem => "Report a problem",
        Text::ThirdPartyLicences => "Third-party licences",
        Text::NotOpened => "That could not be opened on this computer",
        Text::Updates => "Updates",
        Text::UpdatesHelp => {
            "Siltir looks for a new version on GitHub and GitLab when it starts, and once an hour while it is open. It sends nothing about you."
        }
        Text::CheckAutomatically => "Check automatically",
        Text::CheckNow => "Check now",
        Text::StopSkipping => "Offer the skipped version again",
        Text::UpdateAndRestart => "Update and restart",
        Text::RestartNow => "Restart now",
        Text::Cancel => "Cancel",
        Text::SkipVersion => "Skip this version",
        Text::RemoveOldCopy => "Remove the old copy",
        Text::Hide => "Hide",
        Text::LicenceTitle => "Enter your licence key",
        Text::LicenceActivate => "Activate",
        Text::LicenceCheck => "Check now",
        Text::LicenceHowToGet => "How to get a key",
        Text::LicenceSupport => "Need a key, or help with yours? Write to {email}.",
        Text::LicenceAskForKey => {
            "Siltir needs a licence key. Enter the key you received to start using it."
        }
        Text::LicenceInvalid => "That isn't a Siltir licence key. Check it and try again.",
        Text::LicenceElsewhere => {
            "This key is already in use on another computer. To move it to this one, write to {email} and ask for it to be freed."
        }
        Text::LicenceRevoked => {
            "This licence was cancelled, or this computer was released from it. Enter a new key, or write to {email}."
        }
        Text::LicenceEnded => "This licence has ended. To extend it, write to {email}.",
        Text::LicenceEndedOn => "This licence ended on {date}. To extend it, write to {email}.",
        Text::LicenceWithdrawn => {
            "Siltir licences can't be used at the moment. Write to {email} for help."
        }
        Text::LicenceNeedsCheck => {
            "Siltir needs to confirm its licence online. Connect to the internet and press Check now."
        }
        Text::LicenceWait => "Too many attempts. Try again in {minutes} min.",
        Text::LicenceUnreachable => {
            "The licence server can't be reached. Check your internet connection and try again."
        }
        Text::LicenceNotConfirmed => {
            "The licence couldn't be confirmed: the licence server can't be reached. Check your internet connection and try again."
        }
        Text::LicenceNotSaved => {
            "The licence couldn't be saved on this computer. Try again; if it keeps failing, write to {email}."
        }
        Text::LicenceTryAgain => "Try again",
        Text::LicenceEnterKey => "Enter a licence key",
        Text::LicenceTrialStarting => "Starting the trial…",
        Text::LicenceTrialNotStarted => {
            "Connect to the internet to start the trial, or enter a licence key."
        }
        Text::LicenceTrialNotHere => {
            "The trial doesn't work in a virtual machine. Enter a licence key."
        }
        Text::LicenceTrialEnded => {
            "The trial is over. Enter a licence key to go on where you were."
        }
        Text::LicenceTrialLeft => "Trial: {time} left",
        Text::LicenceTrialLastMinute => "Trial: less than a minute left",
        Text::LicenceTrialWarning => {
            "{left}. Your world will be saved, and you can go on with a licence key."
        }
        Text::Licence => "Licence",
        Text::LicenceActive => "Active",
        Text::LicenceTest => "Test licence",
        Text::LicencePermanent => "permanent",
        Text::LicenceEndsOn => "ends on {date}",
        Text::LicenceOffline => {
            "Works without internet until {date}; it renews itself whenever you're online."
        }
        Text::LicenceConnectSoon => {
            "Connect to the internet before {date}, or Siltir will stop until it can confirm its licence."
        }
    }
}
