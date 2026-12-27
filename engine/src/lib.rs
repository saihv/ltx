//! A typesetting engine: Knuth's program, in Rust, and what LaTeX has come to need.
//!
//! `tex.rs` is translated from the published source by `knuth/translate.py`.
//! `host.rs` is what that source leaves to each implementation: files, the terminal
//! and the clock. `primitives.rs` adds the commands of pdfTeX, and the rest makes PDF.

mod fonts;
mod frozen;
pub mod host;
mod image;
mod margins;
mod md5;
mod paint;
mod pdf;
mod primitives;
mod reader;
pub mod session;
#[rustfmt::skip]
pub mod tex;
mod write;

pub use host::{File, Folder, Host, Kind, Now, Sizes, World};
pub use session::{Outcome, Session};
pub use tex::Tex;
