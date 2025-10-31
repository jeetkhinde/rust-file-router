# rust-file-router

A Next.js-inspired file-based routing library for Rust web frameworks.

## Why?

Most Rust web frameworks require manually defining routes. This crate brings the convenience of file-based routing (like Next.js) to Rust.

## Features

- 📁 **File-based routing**: `pages/about.html` → `/about`
- 🔄 **Dynamic routes**: `pages/users/[id].html` → `/users/:id`
- 📑 **Nested layouts**: `pages/users/_layout.html` applies to all `/users/*` routes
- ⚡ **Priority-based matching**: Static routes matched before dynamic
- 🦀 **Zero dependencies**: Pure Rust, no external crates
- 🧪 **Well-tested**: Comprehensive test coverage

## Installation

```toml
[dependencies]
rust-file-router = "0.1"