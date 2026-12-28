/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 11:19:19.598055
+ Revised: 	2026/12/28 11:19:19.598055
*/

//! The licence key, through Clavren, Breren's licence server: which server, product and token keys
//! this build trusts, and what each answer means for the player. Clavren's own client does the
//! activation, the offline token and the checks; `siltir-ui-licence` shows the result.

mod notice;
mod standing;
#[cfg(feature = "test-support")]
pub mod test_support;

pub use clavren_client::{Background, Client, Outcome};
pub use notice::{Notice, can_be_checked, notice_for};
pub use standing::{Standing, standing};

use clavren_client::clock::SystemClock;
use clavren_client::store::FileStore;
use clavren_client::transport::HttpTransport;
use clavren_client::{Config, trusted_keys};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const SERVER: &str = "https://clavren.breren.com";
/// The product's code on the server.
pub const PRODUCT: &str = "siltir";
/// Names the folder the licence is kept in: `%APPDATA%\Breren\siltir\licence.dat`.
const VENDOR: &str = "Breren";
/// What a key looks like, and the longest one that can be typed.
pub const KEY_HINT: &str = "BRN-XXXX-XXXX-XXXX-XXXX";
pub const LONGEST_KEY: usize = 40;
/// The server's public keys: the one in use and the next, so that it can change without locking
/// anyone out. They are what `clavren-admin show-public-key` prints.
pub const TOKEN_KEYS: &[(&str, &str)] = &[
    ("v1", "j3nwtuQyGUnpr2MY888Pjx4OM92Zk5hVjNbG1vAamug"),
    ("v2", "ZHQ5452QCdy6syIlT7OfwNQLyPRKw_JB6DWQRkZUe2s"),
];

/// What a request came back with: the client's answer, or why there was none.
pub type Answer = Result<Outcome, Notice>;

/// This computer's licence, kept in `folder` or, without one, in the usual place of the person
/// signed in. The system protects the file for that person alone.
///
/// # Panics
/// Never: the keys are part of the build, and a test reads them.
#[must_use]
pub fn client(folder: Option<&Path>) -> Arc<Client> {
    let keys = trusted_keys(TOKEN_KEYS).expect("a test reads these same keys");
    let config = Config::new(PRODUCT, keys, env!("CARGO_PKG_VERSION"));
    let path = folder.map_or_else(usual_folder, Path::to_owned).join("licence.dat");
    let store = FileStore::new(path, protector());
    let transport = HttpTransport::new(SERVER);
    Arc::new(Client::new(config, Box::new(store), Box::new(transport), Box::new(SystemClock)))
}

fn usual_folder() -> PathBuf {
    let data = std::env::var_os("APPDATA").map_or_else(std::env::temp_dir, PathBuf::from);
    data.join(VENDOR).join(PRODUCT)
}

#[cfg(windows)]
fn protector() -> Box<dyn clavren_client::store::Protector> {
    Box::new(clavren_client::Dpapi::new(PRODUCT))
}

/// Siltir is only released for Windows. Until another system's protected store is supported, a key
/// can't be saved there, which is better than keeping it in a plain file.
#[cfg(not(windows))]
fn protector() -> Box<dyn clavren_client::store::Protector> {
    use clavren_client::store::{Protector, StoreError};
    struct Nowhere;
    impl Protector for Nowhere {
        fn protect(&self, _: &[u8]) -> Result<Vec<u8>, StoreError> {
            Err(StoreError::Protect(std::io::ErrorKind::Unsupported.into()))
        }
        fn unprotect(&self, _: &[u8]) -> Result<Vec<u8>, StoreError> {
            Err(StoreError::Unprotect(std::io::ErrorKind::Unsupported.into()))
        }
    }
    Box::new(Nowhere)
}

/// Asks the server to accept a key for this computer. It waits for the network.
///
/// # Errors
/// When the licence could not be saved.
pub fn activate(client: &Client, key: &str) -> Answer {
    client.activate(key).or_else(|error| {
        tracing::error!("the licence could not be saved: {error}");
        // Another running copy may have been activated meanwhile, and its licence is loaded now.
        let status = client.status();
        if status.is_licensed() { Ok(status) } else { Err(Notice::NotSaved) }
    })
}

/// Asks the server whether the licence still holds. It waits for the network.
///
/// # Errors
/// When there was no answer. The licence is then as it was.
pub fn check(client: &Client) -> Answer {
    client.check().map_err(|failure| {
        tracing::warn!("the licence check got no answer: {failure}");
        Notice::of_failure(&failure)
    })
}
