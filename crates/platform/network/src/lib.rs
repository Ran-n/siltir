/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 17:10:27.445558
+ Revised: 	2026/12/28 02:18:19.662962
*/

//! Network access: plain HTTPS requests with failures named in words a user can read.
//!
//! Knows nothing about usage or releases; the model crates use it through [`HttpClient`].
//! Proxies are not supported: Siltir connects directly (see `docs/design-decisions.md`).

mod http;

pub use http::{HttpBody, HttpClient, HttpError, HttpOptions, HttpPost, HttpReply, UreqHttp};
