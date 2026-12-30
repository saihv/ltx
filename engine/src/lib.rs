//! A typesetting engine: Knuth's program, in Rust, and what LaTeX has come to need.
//!
//! `tex.rs` is translated from the published source by `knuth/translate.py`.
//! `host.rs` is what that source leaves to each implementation: files, the terminal
//! and the clock. `primitives.rs` adds the commands of pdfTeX, and the rest makes PDF.

mod fonts;
mod frozen;
pub mod host;
mod image;
pub mod look;
mod margins;
pub mod metafont;
#[rustfmt::skip]
mod mf;
mod md5;
mod paint;
mod pdf;
mod primitives;
mod reader;
pub mod session;
#[rustfmt::skip]
pub mod tex;
mod tokens;
mod write;

pub use host::{lines, without_end, File, Folder, Host, Kind, Now, Sizes, World};
/// What LaTeX must be told so that it tells us what it is doing. Read it before the document.
pub const LOOK: &str = include_str!("look.tex");

pub use session::{Outcome, Session};
pub use tex::Tex;
