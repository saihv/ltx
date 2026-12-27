//! A typesetting engine: Knuth's program, in Rust.
//!
//! `tex.rs` is translated from the published source by `knuth/translate.py`.
//! `host.rs` is what that source leaves to each implementation: files, the
//! terminal and the clock.

pub mod host;
#[rustfmt::skip]
pub mod tex;

pub use host::{Folder, Host, Sizes, World};
pub use tex::Tex;
