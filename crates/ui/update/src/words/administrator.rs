/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/22 19:14:41.890338
+ Revised: 	2026/12/28 02:18:23.309326
*/

//! The administrator's copy's reasons, as one sentence each for the banner.

use siltir_language::Language;
use siltir_update::HelperReason;

use super::pick::pick;

/// Why the administrator's copy refused or failed.
pub(super) fn helper_reason(language: Language, reason: HelperReason) -> &'static str {
    let [english, galician] = sentences(reason);
    pick(language, english, galician)
}

/// The sentence for a reason in English and Galician, in that order.
fn sentences(reason: HelperReason) -> [&'static str; 2] {
    match reason {
        HelperReason::Refused => [
            "the download isn't an ordinary file in Siltir's update folder",
            "a descarga non é un ficheiro normal do cartafol de actualizacións de Siltir",
        ],
        HelperReason::Unsigned => [
            "the download isn't signed with Siltir's release key",
            "a descarga non está asinada coa chave de publicación de Siltir",
        ],
        HelperReason::WrongStatement => [
            "the signature is for another version or file",
            "a sinatura é doutra versión ou ficheiro",
        ],
        HelperReason::NotNewer => {
            ["it isn't newer than the running version", "non é máis recente que a versión en uso"]
        }
        HelperReason::Checksum => [
            "the copy beside the program doesn't match the download",
            "a copia xunto ao programa non coincide coa descarga",
        ],
        HelperReason::ReplaceFailed => {
            ["the old program couldn't be replaced", "non se puido substituír o programa anterior"]
        }
        HelperReason::Record => [
            "the installed-app record couldn't be updated",
            "non se puido actualizar o rexistro da aplicación instalada",
        ],
        HelperReason::Setup => {
            ["the installer couldn't be started", "non se puido iniciar o instalador"]
        }
    }
}
