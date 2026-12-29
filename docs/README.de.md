# prefer-header

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/prefer-header?style=social&logo=rust)](https://crates.io/crates/prefer-header)
[![crates.io downloads](https://img.shields.io/crates/d/prefer-header?style=social&logo=rust)](https://crates.io/crates/prefer-header)
[![docs.rs](https://img.shields.io/docsrs/prefer-header?style=social&logo=docsdotrs)](https://docs.rs/prefer-header)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/prefer-header/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/prefer-header/actions/workflows/ci.yml)

Parse den HTTP-Header `Prefer` und erzeuge `Preference-Applied`, wie in
[RFC 7240](https://www.rfc-editor.org/rfc/rfc7240) definiert. Standardmäßig ohne
Abhängigkeiten.

Mit `Prefer` kann ein Client eine kurze Antwort, einen Hintergrundjob oder eine
strengere Validierung anfordern, ohne neuen Endpunkt oder Query-Parameter:

```http
POST /orders HTTP/1.1
Prefer: return=minimal
```

## Verwendung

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

Mit dem Feature `axum-08` ist `Preferences` ein Extractor:

```rust,ignore
async fn create_order(prefer: Preferences) -> impl IntoResponse { /* … */ }
```

Ein vollständiger Server steht in [`examples/axum.rs`](../examples/axum.rs).

## Verhalten

- Das Parsen schlägt nie fehl. Fehlerhafte Elemente werden verworfen und die
  übrigen behalten, weil der RFC von Servern verlangt, zu ignorieren, was sie
  nicht verstehen.
- Bei einer wiederholten Präferenz gewinnt die erste, auch über mehrere Header
  hinweg.
- Bei Namen wird die Groß-/Kleinschreibung nicht beachtet. Ein leerer Wert ist
  gleichbedeutend mit einem fehlenden.
- `Applied` lehnt Namen und Werte ab, die einen weiteren Header einschleusen
  könnten.

## Features

| Feature | Ergänzt |
|---|---|
| `http` | `Preferences::from_headers` und `Applied::write_to`, das auch `Vary` setzt |
| `axum-08` | Den Extractor für axum 0.8. Schließt `http` ein |

Die axum-Version ist Teil des Feature-Namens, damit ein neues axum-Release
unterstützt werden kann, ohne die 1.x-API dieses Crates zu brechen.

## Minimal unterstützte Rust-Version

Rust 1.88.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst
[CONTRIBUTING.md](../CONTRIBUTING.md) und nutze die
[Discussions](https://github.com/fernandodilland/prefer-header/discussions) für
Fragen.

## Lizenz

[prefer-header](https://github.com/fernandodilland/prefer-header) wird unter der
[MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
