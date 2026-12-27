use engine::{Folder, Host, Sizes, Tex};
use std::sync::Arc;

/// Knuth's program at the terminal, as he left it. `--torture` gives it the sizes
/// that his torture test asks for.
fn main() {
    let torture = std::env::args().any(|a| a == "--torture");
    let sizes = if torture { Sizes::torture() } else { Sizes::standard() };
    std::process::exit(Tex::new(Host::new(Arc::new(Folder(".".into()))), sizes).go());
}
