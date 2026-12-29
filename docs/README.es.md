# prefer-header

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/prefer-header?style=social&logo=rust)](https://crates.io/crates/prefer-header)
[![crates.io downloads](https://img.shields.io/crates/d/prefer-header?style=social&logo=rust)](https://crates.io/crates/prefer-header)
[![docs.rs](https://img.shields.io/docsrs/prefer-header?style=social&logo=docsdotrs)](https://docs.rs/prefer-header)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/prefer-header/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/prefer-header/actions/workflows/ci.yml)

Interpreta el encabezado HTTP `Prefer` y construye `Preference-Applied`, como se
definen en [RFC 7240](https://www.rfc-editor.org/rfc/rfc7240). Sin dependencias
de forma predeterminada.

`Prefer` permite que un cliente pida una respuesta corta, un trabajo en segundo
plano o una validación más estricta sin un nuevo endpoint ni parámetro de
consulta:

```http
POST /orders HTTP/1.1
Prefer: return=minimal
```

## Uso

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

Con la opción `axum-08`, `Preferences` es un extractor:

```rust,ignore
async fn create_order(prefer: Preferences) -> impl IntoResponse { /* … */ }
```

Consulta [`examples/axum.rs`](../examples/axum.rs) para ver un servidor completo.

## Comportamiento

- La interpretación nunca falla. Los elementos mal formados se descartan y el
  resto se conserva, porque el RFC pide que los servidores ignoren lo que no
  entienden.
- Si una preferencia se repite, gana la primera, también entre varios
  encabezados.
- Los nombres no distinguen entre mayúsculas y minúsculas. Un valor vacío
  equivale a uno ausente.
- `Applied` rechaza nombres y valores que podrían inyectar otro encabezado.

## Opciones

| Opción | Agrega |
|---|---|
| `http` | `Preferences::from_headers` y `Applied::write_to`, que además define `Vary` |
| `axum-08` | El extractor para axum 0.8. Implica `http` |

La versión de axum forma parte del nombre de la opción para poder soportar una
nueva versión de axum sin romper la API 1.x de esta biblioteca.

## Versión mínima de Rust

Rust 1.88.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero
lee [CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/prefer-header/discussions) para las preguntas.

## Licencia

[prefer-header](https://github.com/fernandodilland/prefer-header) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
