# prefer-header

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/prefer-header?style=social&logo=rust)](https://crates.io/crates/prefer-header)
[![crates.io downloads](https://img.shields.io/crates/d/prefer-header?style=social&logo=rust)](https://crates.io/crates/prefer-header)
[![docs.rs](https://img.shields.io/docsrs/prefer-header?style=social&logo=docsdotrs)](https://docs.rs/prefer-header)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/prefer-header/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/prefer-header/actions/workflows/ci.yml)

Analysez l'en-tête HTTP `Prefer` et construisez `Preference-Applied`, tels que
définis dans la [RFC 7240](https://www.rfc-editor.org/rfc/rfc7240). Aucune
dépendance par défaut.

`Prefer` permet à un client de demander une réponse courte, une tâche en
arrière-plan ou une validation plus stricte sans nouveau point de terminaison ni
paramètre de requête :

```http
POST /orders HTTP/1.1
Prefer: return=minimal
```

## Utilisation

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

Avec la fonctionnalité `axum-08`, `Preferences` est un extracteur :

```rust,ignore
async fn create_order(prefer: Preferences) -> impl IntoResponse { /* … */ }
```

Consultez [`examples/axum.rs`](../examples/axum.rs) pour un serveur complet.

## Comportement

- L'analyse n'échoue jamais. Les membres mal formés sont écartés et les autres
  sont conservés, car la RFC demande aux serveurs d'ignorer ce qu'ils ne
  comprennent pas.
- La première occurrence d'une préférence répétée l'emporte, y compris sur
  plusieurs en-têtes.
- Les noms sont insensibles à la casse. Une valeur vide équivaut à une valeur
  absente.
- `Applied` refuse les noms et les valeurs qui pourraient injecter un autre
  en-tête.

## Fonctionnalités

| Fonctionnalité | Ajoute |
|---|---|
| `http` | `Preferences::from_headers` et `Applied::write_to`, qui définit également `Vary` |
| `axum-08` | L'extracteur pour axum 0.8. Implique `http` |

La version d'axum fait partie du nom de la fonctionnalité afin qu'une nouvelle
version d'axum puisse être prise en charge sans casser l'API 1.x de cette crate.

## Version minimale de Rust prise en charge

Rust 1.88.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus.
Lisez d'abord [CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/prefer-header/discussions) pour
vos questions.

## Licence

[prefer-header](https://github.com/fernandodilland/prefer-header) est distribué
sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
