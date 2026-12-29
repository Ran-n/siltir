/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 11:19:19.919141
+ Revised: 	2026/12/29 11:13:04.078958
*/

//! The real licence server, only when asked for, with the product's test key and nothing saved:
//! `SILTIR_LICENCE_TEST_KEY=<key> cargo test -p siltir-licence live -- --ignored`

use clavren_client::clock::SystemClock;
use clavren_client::store::MemoryStore;
use clavren_client::transport::HttpTransport;
use clavren_client::{Client, Config, trusted_keys};
use siltir_licence::{Outcome, PRODUCT, SERVER, TOKEN_KEYS};

/// A client that keeps nothing, and a name the administrator recognises.
fn client(change: impl FnOnce(Config) -> Config) -> Client {
    let keys = trusted_keys(TOKEN_KEYS).expect("the keys are read");
    let mut config = Config::new(PRODUCT, keys, env!("CARGO_PKG_VERSION"));
    config.device_name = format!("{} (live test)", config.device_name);
    let store = Box::new(MemoryStore::default());
    let transport = Box::new(HttpTransport::new(SERVER));
    Client::new(change(config), store, transport, Box::new(SystemClock))
}

#[test]
#[ignore = "asks clavren.breren.com, with the test key in SILTIR_LICENCE_TEST_KEY"]
fn the_test_key_activates_and_is_checked() {
    let key = std::env::var("SILTIR_LICENCE_TEST_KEY").expect("the variable holds the test key");
    let client = client(|config| config);
    let activated = client.activate(&key).expect("an answer that can be kept");
    assert!(matches!(activated, Outcome::Licensed { test: true, .. }), "{activated:?}");
    assert!(client.check().expect("an answer").is_licensed());
}

/// The trial belongs to a computer that doesn't exist, so that no real one loses its own. The first
/// run begins it, and later ones find it used up, as another copy on the same computer would.
#[test]
#[ignore = "asks clavren.breren.com"]
fn the_product_has_a_trial() {
    let client = client(|config| config.with_trial_on("siltir live test"));
    let answer = client.check().expect("an answer");
    println!("{answer:?}");
    assert!(matches!(answer, Outcome::Trial { .. } | Outcome::TrialEnded), "{answer:?}");
}
