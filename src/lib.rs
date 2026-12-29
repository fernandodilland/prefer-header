//! Parse the HTTP `Prefer` request header and build the matching
//! `Preference-Applied` response header, as defined in [RFC 7240].
//!
//! `Prefer` lets a client say *how* it would like a request to be handled: a
//! short answer instead of the full resource, a background job instead of a long
//! wait, strict instead of lenient validation. The server is free to ignore it.
//!
//! ```
//! use prefer_header::{Applied, Preferences, Return};
//! use std::time::Duration;
//!
//! let prefer = Preferences::parse("respond-async, wait=10, return=minimal");
//!
//! assert!(prefer.respond_async());
//! assert_eq!(prefer.wait(), Some(Duration::from_secs(10)));
//! assert_eq!(prefer.return_preference(), Some(Return::Minimal));
//!
//! // Tell the client which preferences were honoured.
//! let applied = Applied::new().respond_async().return_preference(Return::Minimal);
//! assert_eq!(applied.to_string(), "respond-async, return=minimal");
//! ```
//!
//! # Parsing never fails
//!
//! RFC 7240 requires servers to ignore preferences they do not understand, so
//! [`Preferences::parse`] has no error case. A malformed member is dropped and
//! the well-formed ones around it are kept. When a preference is repeated, the
//! first one wins, also as the RFC requires.
//!
//! # Features
//!
//! There are no dependencies by default.
//!
//! - `http`: read from and write to [`http::HeaderMap`](https://docs.rs/http).
//! - `axum-08`: use [`Preferences`] as an extractor in axum 0.8 handlers.
//!
//! [RFC 7240]: https://www.rfc-editor.org/rfc/rfc7240
#![cfg_attr(docsrs, feature(doc_cfg))]

mod applied;
#[cfg(feature = "axum-08")]
mod axum;
#[cfg(feature = "http")]
mod headers;
mod preference;
mod syntax;

pub use applied::{Applied, InvalidPreference};
pub use preference::{Handling, Preference, Preferences, Return};

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
