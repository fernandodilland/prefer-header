# prefer-header

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/prefer-header?style=social&logo=rust)](https://crates.io/crates/prefer-header)
[![crates.io downloads](https://img.shields.io/crates/d/prefer-header?style=social&logo=rust)](https://crates.io/crates/prefer-header)
[![docs.rs](https://img.shields.io/docsrs/prefer-header?style=social&logo=docsdotrs)](https://docs.rs/prefer-header)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/prefer-header/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/prefer-header/actions/workflows/ci.yml)

[RFC 7240](https://www.rfc-editor.org/rfc/rfc7240) の定義に従って、HTTP の `Prefer` ヘッダーを解析し、`Preference-Applied` を組み立てます。デフォルトでは依存クレートはありません。

`Prefer` を使うと、クライアントは新しいエンドポイントやクエリパラメーターを追加しなくても、短い応答、バックグラウンドジョブ、より厳密な検証を要求できます。

```http
POST /orders HTTP/1.1
Prefer: return=minimal
```

## 使い方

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

`axum-08` フィーチャーを有効にすると、`Preferences` をエクストラクターとして使えます。

```rust,ignore
async fn create_order(prefer: Preferences) -> impl IntoResponse { /* … */ }
```

完全なサーバーの例は [`examples/axum.rs`](../examples/axum.rs) を参照してください。

## 動作

- 解析は失敗しません。不正な形式の要素は破棄し、残りを保持します。RFC がサーバーに対し、理解できないものは無視するよう求めているためです。
- 同じ preference が繰り返された場合は、複数のヘッダーにまたがる場合も含めて、最初のものが優先されます。
- 名前は大文字と小文字を区別しません。空の値は、値がない場合と同じです。
- `Applied` は、別のヘッダーを注入できる名前や値を拒否します。

## フィーチャー

| フィーチャー | 追加されるもの |
|---|---|
| `http` | `Preferences::from_headers` と `Applied::write_to`。後者は `Vary` も設定します |
| `axum-08` | axum 0.8 向けのエクストラクター。`http` も有効になります |

フィーチャー名に axum のバージョンが含まれているのは、このクレートの 1.x API を壊さずに axum の新しいリリースに対応できるようにするためです。

## サポートする最小の Rust バージョン

Rust 1.88 です。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/prefer-header/discussions) をご利用ください。

## ライセンス

[prefer-header](https://github.com/fernandodilland/prefer-header) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
