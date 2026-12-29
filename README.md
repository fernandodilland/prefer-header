# prefer-header

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/prefer-header?style=social&logo=rust)](https://crates.io/crates/prefer-header)
[![crates.io downloads](https://img.shields.io/crates/d/prefer-header?style=social&logo=rust)](https://crates.io/crates/prefer-header)
[![docs.rs](https://img.shields.io/docsrs/prefer-header?style=social&logo=docsdotrs)](https://docs.rs/prefer-header)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/prefer-header/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/prefer-header/actions/workflows/ci.yml)

Parse the HTTP `Prefer` header and build `Preference-Applied`, as defined in
[RFC 7240](https://www.rfc-editor.org/rfc/rfc7240). No dependencies by default.

`Prefer` lets a client ask for a short answer, a background job or stricter
validation without a new endpoint or query parameter:

```http
POST /orders HTTP/1.1
Prefer: return=minimal
```

## Usage

```sh
cargo add prefer-header
```

```rust
use prefer_header::{Applied, Preferences, Return};

let prefer = Preferences::parse("respond-async, wait=10, return=minimal");
assert!(prefer.respond_async());
assert_eq!(prefer.return_preference(), Some(Return::Minimal));

let applied = Applied::new().return_preference(Return::Minimal);
assert_eq!(applied.to_string(), "return=minimal");
```

With the `axum-08` feature, `Preferences` is an extractor:

```rust,ignore
async fn create_order(prefer: Preferences) -> impl IntoResponse { /* … */ }
```

See [`examples/axum.rs`](examples/axum.rs) for a complete server.

## Behaviour

- Parsing never fails. Malformed members are dropped and the rest are kept,
  because the RFC asks servers to ignore what they do not understand.
- The first of a repeated preference wins, across several headers too.
- Names are case-insensitive. An empty value equals a missing one.
- `Applied` refuses names and values that could inject another header.

## Features

| Feature | Adds |
|---|---|
| `http` | `Preferences::from_headers` and `Applied::write_to`, which also sets `Vary` |
| `axum-08` | The extractor for axum 0.8. Implies `http` |

The axum version is part of the feature name so that a new axum release can be
supported without breaking this crate's 1.x API.

## Minimum supported Rust version

Rust 1.88.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/prefer-header/discussions) for questions.

## License

[prefer-header](https://github.com/fernandodilland/prefer-header) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
