//! # rust-file-router
//!
//! A Next.js-inspired file-based routing library for Rust web frameworks.
//!
//! ## Features
//! - File-based routing with `[param]` syntax for dynamic routes
//! - Layout hierarchy with `_layout` files
//! - Priority-based route matching (static routes before dynamic)
//! - Zero external dependencies
//!
//! ## Example
//! ```rust
//! use rust_file_router::{Route, Router};
//!
//! let mut router = Router::new();
//! router.add_route(Route::from_path("pages/index.html", "pages"));
//! router.add_route(Route::from_path("pages/users/[id].html", "pages"));
//! router.sort_routes();
//!
//! // Match incoming request
//! let route_match = router.match_route("/users/123").unwrap();
//! assert_eq!(route_match.params.get("id"), Some(&"123".to_string()));
//! ```

mod route;

pub use route::{Route, RouteMatch, Router};
