# prefer-header

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/prefer-header?style=social&logo=rust)](https://crates.io/crates/prefer-header)
[![crates.io downloads](https://img.shields.io/crates/d/prefer-header?style=social&logo=rust)](https://crates.io/crates/prefer-header)
[![docs.rs](https://img.shields.io/docsrs/prefer-header?style=social&logo=docsdotrs)](https://docs.rs/prefer-header)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/prefer-header/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/prefer-header/actions/workflows/ci.yml)

按照 [RFC 7240](https://www.rfc-editor.org/rfc/rfc7240) 的定义，解析 HTTP `Prefer` 头并构建 `Preference-Applied`。默认没有任何依赖。

借助 `Prefer`，客户端无需新的端点或查询参数，就可以请求简短的应答、后台任务或更严格的校验：

```http
POST /orders HTTP/1.1
Prefer: return=minimal
```

## 用法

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

启用 `axum-08` feature 后，`Preferences` 就是一个提取器：

```rust,ignore
async fn create_order(prefer: Preferences) -> impl IntoResponse { /* … */ }
```

完整的服务器示例见 [`examples/axum.rs`](../examples/axum.rs)。

## 行为

- 解析永远不会失败。格式错误的成员会被丢弃，其余成员会保留，因为 RFC 要求服务器忽略它们无法理解的内容。
- 重复的偏好项以第一个为准，跨多个头时也是如此。
- 名称不区分大小写。空值等同于没有值。
- `Applied` 会拒绝可能注入另一个头的名称和值。

## Features

| Feature | 添加的内容 |
|---|---|
| `http` | `Preferences::from_headers` 和 `Applied::write_to`，后者还会设置 `Vary` |
| `axum-08` | 适用于 axum 0.8 的提取器。隐含启用 `http` |

axum 版本号是 feature 名称的一部分，这样在支持新的 axum 版本时，不会破坏本 crate 的 1.x API。

## 最低支持的 Rust 版本

Rust 1.88。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/prefer-header/discussions) 提问。

## 许可证

[prefer-header](https://github.com/fernandodilland/prefer-header) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
