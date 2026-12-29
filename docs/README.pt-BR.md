# prefer-header

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/prefer-header?style=social&logo=rust)](https://crates.io/crates/prefer-header)
[![crates.io downloads](https://img.shields.io/crates/d/prefer-header?style=social&logo=rust)](https://crates.io/crates/prefer-header)
[![docs.rs](https://img.shields.io/docsrs/prefer-header?style=social&logo=docsdotrs)](https://docs.rs/prefer-header)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/prefer-header/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/prefer-header/actions/workflows/ci.yml)

Faça o parsing do cabeçalho HTTP `Prefer` e monte o `Preference-Applied`,
conforme definido na [RFC 7240](https://www.rfc-editor.org/rfc/rfc7240). Sem
dependências por padrão.

O `Prefer` permite que um cliente peça uma resposta curta, um job em segundo
plano ou uma validação mais rigorosa sem um novo endpoint ou parâmetro de query:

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

Com a feature `axum-08`, `Preferences` é um extractor:

```rust,ignore
async fn create_order(prefer: Preferences) -> impl IntoResponse { /* … */ }
```

Veja [`examples/axum.rs`](../examples/axum.rs) para um servidor completo.

## Comportamento

- O parsing nunca falha. Membros malformados são descartados e os demais são
  mantidos, porque a RFC pede que os servidores ignorem o que não entendem.
- A primeira ocorrência de uma preferência repetida vence, inclusive entre
  vários cabeçalhos.
- Os nomes não diferenciam maiúsculas de minúsculas. Um valor vazio equivale a
  um ausente.
- `Applied` recusa nomes e valores que poderiam injetar outro cabeçalho.

## Features

| Feature | O que adiciona |
|---|---|
| `http` | `Preferences::from_headers` e `Applied::write_to`, que também define `Vary` |
| `axum-08` | O extractor para axum 0.8. Implica `http` |

A versão do axum faz parte do nome da feature para que uma nova versão do axum
possa ser suportada sem quebrar a API 1.x deste crate.

## Versão mínima de Rust suportada

Rust 1.88.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o
[CONTRIBUTING.md](../CONTRIBUTING.md) e use as
[Discussions](https://github.com/fernandodilland/prefer-header/discussions) para
perguntas.

## Licença

O [prefer-header](https://github.com/fernandodilland/prefer-header) é
distribuído sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
