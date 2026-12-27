//! The English texts.

use crate::Text;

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
        Text::HelpSpade => "Left button digs, right button puts down, Q changes what",
        Text::HelpRake => "Hold the left button to make the ground level with your feet",
        Text::HelpHoe => "Left button turns the ground into a field",
        Text::HelpWateringCan => "Left button waters a field",
        Text::HelpSeeds => "Left button sows",
        Text::Harvested => "Harvested: {amount} {crop}",
        Text::HarvestedCrossed => "Harvested: {amount} {crop}. Its seeds are crossed with the plant beside it",
        Text::NoEarth => "You need a whole earth to put down. Dig some first",
        Text::NoSeeds => "You have no {crop} seeds left. Harvest some to get more",
        Text::PoorSoil => "Nothing would grow here. Try flat grass or earth",
        Text::NotTilled => "Turn the ground with the hoe first",
        Text::NotRipe => "It is not ripe yet",
        Text::RipeIn => "{crop}, {part} % grown",
        Text::Ripe => "{crop}, ripe",
        Text::PressToHarvest => "E harvests",
        Text::Dry => "Dry soil: water it and it grows faster",
        Text::TooCold => "Too cold for it: it grows slowly or not at all",
        Text::TooHot => "Too hot for it: it grows slowly or not at all",
        Text::Day => "Day {day}, {time}, {degrees} °C",
        Text::Paused => "Paused",
        Text::Continue => "Continue",
        Text::LanguageName => "Language",
        Text::SaveAndQuit => "Save and quit",
        Text::Controls => {
            "WASD to walk, Shift to run, Space to jump\n1 to 8 or the wheel to choose a tool\nE to harvest, V to change the view, Esc to pause"
        }
        Text::GrowingTheWorld => "Growing the world…",
        Text::SaveFailed => "The world could not be saved. Check that the disk has room",
        Text::LoadFailed => "The saved world could not be read. It was left as it is",
    }
}
