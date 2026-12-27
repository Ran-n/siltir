//! Os textos en galego.

use crate::Text;

pub const fn say(text: Text) -> &'static str {
    match text {
        Text::Spade => "Pa",
        Text::Rake => "Angazo",
        Text::Hoe => "Sacho",
        Text::WateringCan => "Regadeira",
        Text::SeedsOf => "Sementes de {crop}",
        Text::Wheat => "Trigo",
        Text::Cabbage => "Repolo",
        Text::Pumpkin => "Cabaza",
        Text::Duskbell => "Campá do solpor",
        Text::Soil => "Terra",
        Text::Sand => "Area",
        Text::Clay => "Barro",
        Text::Stone => "Pedra",
        Text::Snow => "Neve",
        Text::Copper => "Mena de cobre",
        Text::Iron => "Mena de ferro",
        Text::Crystal => "Cristal",
        Text::HelpSpade => "Botón esquerdo para cavar, dereito para botar, Q para mudar o que botas",
        Text::HelpRake => "Mantén o botón esquerdo para igualar o chan á altura dos teus pés",
        Text::HelpHoe => "O botón esquerdo fai do chan unha leira",
        Text::HelpWateringCan => "O botón esquerdo rega a leira",
        Text::HelpSeeds => "O botón esquerdo sementa",
        Text::Harvested => "Colleita: {amount} de {crop}",
        Text::HarvestedCrossed => "Colleita: {amount} de {crop}. As sementes saíron cruzadas coa planta do lado",
        Text::NoEarth => "Cómpre unha palada enteira para botar. Cava un pouco antes",
        Text::NoSeeds => "Non che quedan sementes de {crop}. Colleita para teres máis",
        Text::PoorSoil => "Aquí non medraría nada. Proba nun sitio chan con herba ou terra",
        Text::NotTilled => "Antes hai que remover o chan co sacho",
        Text::NotRipe => "Aínda non está no punto",
        Text::RipeIn => "{crop}, medrou un {part} %",
        Text::Ripe => "{crop}, no punto",
        Text::PressToHarvest => "E para colleitar",
        Text::Dry => "Terra seca: se a regas, medra máis axiña",
        Text::TooCold => "Vai moito frío para ela: medra amodo ou nada",
        Text::TooHot => "Vai moita calor para ela: medra amodo ou nada",
        Text::Day => "Día {day}, {time}, {degrees} °C",
        Text::Paused => "En pausa",
        Text::Continue => "Continuar",
        Text::LanguageName => "Lingua",
        Text::SaveAndQuit => "Gardar e saír",
        Text::Controls => {
            "WASD para andar, Maiús para correr, Espazo para saltar\nDo 1 ao 8 ou a roda para escoller a ferramenta\nE para colleitar, V para mudar a vista, Esc para pausar"
        }
        Text::GrowingTheWorld => "O mundo está a medrar…",
        Text::SaveFailed => "Non se puido gardar o mundo. Mira se queda sitio no disco",
        Text::LoadFailed => "Non se puido ler o mundo gardado. Quedou tal como estaba",
    }
}
