/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 19:49:08.300037
+ Revised: 	2026/12/28 22:23:39.794615
*/

//! Os textos en galego.

use crate::Text;

pub const MONTHS: [&str; 12] = [
    "xaneiro", "febreiro", "marzo", "abril", "maio", "xuño", "xullo", "agosto", "setembro",
    "outubro", "novembro", "decembro",
];

#[expect(clippy::too_many_lines, reason = "one line for each text, and nothing else")]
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
        Text::HelpSpade => {
            "Botón esquerdo para cavar, dereito para botar, o do medio colle a terra que miras"
        }
        Text::HelpRake => "Mantén o botón dereito para igualar o chan á altura dos teus pés",
        Text::HelpHoe => "O botón dereito fai do chan unha leira",
        Text::HelpWateringCan => "O botón dereito rega a leira",
        Text::HelpSeeds => "O botón dereito sementa",
        Text::Harvested => "Colleita: {amount} de {crop}",
        Text::HarvestedCrossed => {
            "Colleita: {amount} de {crop}. As sementes saíron cruzadas coa planta do lado"
        }
        Text::NoEarth => "Cómpre unha palada enteira para botar. Cava un pouco antes",
        Text::NoSeeds => "Non che quedan sementes de {crop}. Colleita para teres máis",
        Text::PoorSoil => "Aquí non medraría nada. Proba nun sitio chan con herba ou terra",
        Text::NotTilled => "Antes hai que remover o chan co sacho",
        Text::NotRipe => "Aínda non está no punto",
        Text::RipeIn => "{crop}, medrou un {part} %",
        Text::Ripe => "{crop}, no punto",
        Text::PressToHarvest => "Botón esquerdo para colleitar",
        Text::Dry => "Terra seca: se a regas, medra máis axiña",
        Text::TooCold => "Vai moito frío para ela: medra amodo ou nada",
        Text::TooHot => "Vai moita calor para ela: medra amodo ou nada",
        Text::Day => "Día {day}, {time}, {degrees} °C",
        Text::Paused => "En pausa",
        Text::Continue => "Continuar",
        Text::SaveAndLeave => "Gardar e saír",
        Text::Controls => {
            "WASD para andar, Ctrl ou W dúas veces para correr, Maiús para agacharte, Espazo para saltar\nDo 1 ao 9 ou a roda para escoller a ferramenta\nBotón esquerdo para cavar, romper, apañar e colleitar; dereito para usar o que levas; o do medio colle o que miras\nQ para tirar o que levas, ou Ctrl e Q para tiralo todo; o que hai no chan cóllese pasando por riba\nE para o saco, F5 para mudar a vista, F1 para agochar os textos, F2 para sacar unha foto, F11 para a pantalla completa, Esc para pausar"
        }
        Text::GrowingTheWorld => "O mundo está a medrar…",
        Text::Axe => "Machado",
        Text::HelpAxe => "Mantén o botón esquerdo sobre unha árbore para talala",
        Text::Bag => "Saco",
        Text::HelpBag => {
            "Preme nunha cousa para poñela no sitio escollido, ou apunta a ela e preme do 1 ao 9. Co E péchase o saco"
        }
        Text::HelpFind => "O botón dereito pousa o que levas",
        Text::NeedsTurf => "Só vive onde medra a herba",
        Text::NoneLeft => "Xa non che queda: {name}",
        Text::WoodBlock => "Bloque de madeira",
        Text::WoodSlab => "Taboleiro de madeira",
        Text::WoodStairs => "Chanzos de madeira",
        Text::WoodRoof => "Tellado de táboa",
        Text::StoneBlock => "Bloque de pedra",
        Text::StoneSlab => "Laxe de pedra",
        Text::StoneStairs => "Chanzos de pedra",
        Text::StoneRoof => "Tellado de lousa",
        Text::Fence => "Valado",
        Text::Door => "Porta",
        Text::Ladder => "Escada de man",
        Text::Torch => "Facho",
        Text::HelpPiece => "O botón dereito constrúe, o esquerdo recolle unha peza",
        Text::NoRoom => "Hai algo no medio",
        Text::Missing => "Antes cómpreche: {amount} de {name}",
        Text::PressToTake => "Botón esquerdo para recollela",
        Text::PressToSwing => "O botón dereito ábrea e péchaa",
        Text::Chest => "Arca",
        Text::HelpChest => {
            "Preme nunha cousa para pasala toda, ou con Maiús para pasar unha. Co Q tírala, e co E pecha"
        }
        Text::ChestFull => "Xa non cabe máis",
        Text::Hopper => "Moega",
        Text::HelpHopper => {
            "Enriba dunha arca, garda nela o que cae dentro. Debaixo dela, vaina baleirando"
        }
        Text::PressToOpen => "O botón dereito ábrea",
        Text::FullBy => "{things} de {room}",
        Text::Wood => "Madeira",
        Text::Stick => "Pau",
        Text::Pebble => "Seixo",
        Text::Grass => "Herba alta",
        Text::Mushroom => "Cogomelo",
        Text::Daisy => "Margarida",
        Text::Buttercup => "Botón de ouro",
        Text::Poppy => "Mapoula",
        Text::Violet => "Violeta",
        Text::Mallow => "Malva",
        Text::Rock => "Rocha",
        Text::Oak => "Carballo",
        Text::Cherry => "Cerdeira",
        Text::Birch => "Bidueiro",
        Text::Pine => "Piñeiro",
        Text::Gathered => "Apañaches: {amount} de {name}",
        Text::NeedsAxe => "As árbores só caen co machado",
        Text::PressToGather => "Botón esquerdo para apañar",
        Text::FellWithAxe => "Tálase co machado",
        Text::StrikeToBreak => "Mantén o botón esquerdo para rompela",
        Text::GraphicsFull => {
            "A tarxeta gráfica quedou sen memoria e Siltir tivo que pechar. Antes de volver abrilo, pecha outros programas que a usen ou fai máis pequena a ventá do xogo."
        }
        Text::GraphicsFailed => {
            "Algo fallou cos gráficos e Siltir tivo que pechar. Se volve pasar, pecha outros programas que usen a tarxeta gráfica e actualiza o seu controlador."
        }
        Text::GameBroke => "Algo fallou e Siltir tivo que pechar.",
        Text::WorldIsSaved => "O teu mundo está gardado.",
        Text::WorldAsLastSaved => {
            "Os teus mundos quedan como estaban cando se gardaron por última vez."
        }
        Text::LogIsAt => "Os detalles están en {path}",
        Text::FieldOfView => "Campo de visión",
        Text::Look => "Aspecto",
        Text::LookRealistic => "Realista",
        Text::LookCartoon => "Debuxos animados",
        Text::NewWorld => "Crear un mundo novo",
        Text::NewWorldName => "O meu mundo",
        Text::YourWorlds => "Os teus mundos",
        Text::OnDay => "Día {day}",
        Text::WorldUnreadable => "Non se puido ler este mundo. Quedou tal como estaba",
        Text::WorldName => "Nome",
        Text::Seed => "Semente",
        Text::SeedHelp => {
            "O mesmo número ou as mesmas palabras dan sempre a mesma terra. Déixaa baleira para unha sorpresa"
        }
        Text::Create => "Crear",
        Text::Back => "Volver",
        Text::Quit => "Saír",
        Text::PictureSaved => "Foto gardada",
        Text::SaveFailed => "Non se puido gardar o mundo. Mira se queda sitio no disco",
        Text::LoadFailed => "Non se puido ler o mundo gardado. Quedou tal como estaba",
        Text::WorldInUse => "Este mundo xa está aberto noutro Siltir",
        Text::SettingsNotSaved => {
            "Non se puido gardar o que escolliches. Vale ata que peches o xogo"
        }
        Text::CloseUnsaved => {
            "Non se puido gardar o mundo. Libera espazo no disco, ou pecha o xogo outra vez para saír sen gardar"
        }
        Text::PictureFailed => "Non se puido gardar a foto. Mira se queda sitio no disco",
        Text::WorldTooNew => {
            "Este mundo fíxoo unha versión máis nova de Siltir. Actualiza o xogo para abrilo"
        }
        Text::About => "Acerca de Siltir",
        Text::Tagline => "Un mundo aberto sen fin que podes cavar, construír e poñer a traballar",
        Text::MadeBy => "Feito por {author} · {contact}",
        Text::OfBreren => "Un xogo de Breren",
        Text::SourceCode => "Código fonte",
        Text::AllVersions => "Todas as versións",
        Text::WhatIsNew => "Novidades",
        Text::ReportProblem => "Informar dun problema",
        Text::ThirdPartyLicences => "Licenzas de terceiros",
        Text::NotOpened => "Non se puido abrir iso neste ordenador",
        Text::Updates => "Actualizacións",
        Text::UpdatesHelp => {
            "Siltir busca unha versión nova en GitHub e GitLab ao abrirse, e unha vez por hora mentres segue aberto. Non envía nada sobre ti."
        }
        Text::CheckAutomatically => "Buscar automaticamente",
        Text::CheckNow => "Buscar agora",
        Text::StopSkipping => "Volver ofrecer a versión omitida",
        Text::UpdateAndRestart => "Actualizar e reiniciar",
        Text::RestartNow => "Reiniciar agora",
        Text::Cancel => "Cancelar",
        Text::SkipVersion => "Omitir esta versión",
        Text::RemoveOldCopy => "Quitar a copia antiga",
        Text::Hide => "Ocultar",
        Text::LicenceTitle => "Escribe a túa clave de licenza",
        Text::LicenceActivate => "Activar",
        Text::LicenceCheck => "Comprobar agora",
        Text::LicenceHowToGet => "Como conseguir unha clave",
        Text::LicenceSupport => "Precisas unha clave, ou axuda coa túa? Escribe a {email}.",
        Text::LicenceAskForKey => {
            "Siltir precisa unha clave de licenza. Escribe a que recibiches para comezar a xogar."
        }
        Text::LicenceInvalid => {
            "Esa non é unha clave de licenza de Siltir. Revísaa e téntao de novo."
        }
        Text::LicenceElsewhere => {
            "Esta clave xa se está a usar noutro ordenador. Para pasala a este, escribe a {email} e pide que a liberen."
        }
        Text::LicenceRevoked => {
            "Esta licenza cancelouse, ou este ordenador deixou de tela. Escribe unha clave nova ou contacta con {email}."
        }
        Text::LicenceEnded => "Esta licenza rematou. Para ampliala, escribe a {email}.",
        Text::LicenceEndedOn => "Esta licenza rematou o {date}. Para ampliala, escribe a {email}.",
        Text::LicenceWithdrawn => {
            "Agora mesmo non se poden usar as licenzas de Siltir. Escribe a {email} se precisas axuda."
        }
        Text::LicenceNeedsCheck => {
            "Siltir ten que confirmar a súa licenza en liña. Conéctate a internet e preme Comprobar agora."
        }
        Text::LicenceWait => "Demasiados intentos. Téntao de novo en {minutes} min.",
        Text::LicenceUnreachable => {
            "Non se pode contactar co servidor de licenzas. Comproba a conexión a internet e téntao de novo."
        }
        Text::LicenceNotConfirmed => {
            "Non se puido confirmar a licenza: non se pode contactar co servidor de licenzas. Comproba a conexión a internet e téntao de novo."
        }
        Text::LicenceNotSaved => {
            "Non se puido gardar a licenza neste ordenador. Téntao de novo; se segue fallando, escribe a {email}."
        }
        Text::LicenceTryAgain => "Tentar de novo",
        Text::LicenceEnterKey => "Escribir unha clave de licenza",
        Text::LicenceTrialStarting => "Comezando a proba…",
        Text::LicenceTrialNotStarted => {
            "Conéctate a internet para comezar a proba, ou escribe unha clave de licenza."
        }
        Text::LicenceTrialNotHere => {
            "A proba non funciona nunha máquina virtual. Escribe unha clave de licenza."
        }
        Text::LicenceTrialEnded => {
            "A proba rematou. Escribe unha clave de licenza para seguir onde estabas."
        }
        Text::LicenceTrialLeft => "Proba: quedan {time}",
        Text::LicenceTrialLastMinute => "Proba: queda menos dun minuto",
        Text::LicenceTrialWarning => {
            "{left}. O teu mundo gardarase, e poderás seguir cunha clave de licenza."
        }
        Text::Licence => "Licenza",
        Text::LicenceActive => "Activa",
        Text::LicenceTest => "Licenza de proba",
        Text::LicencePermanent => "permanente",
        Text::LicenceEndsOn => "remata o {date}",
        Text::LicenceOffline => {
            "Funciona sen internet ata o {date}; renóvase soa cando tes conexión."
        }
        Text::LicenceConnectSoon => {
            "Conéctate a internet antes do {date}, ou Siltir parará ata que poida confirmar a súa licenza."
        }
    }
}
