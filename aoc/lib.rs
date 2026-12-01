
// this is basically an include
// we look for a grid.rs or grid/mod.rs file
pub mod grid;
pub mod input;
pub mod parse;
pub mod vec2;

// this is basically a using to reexport/ shorten the name
pub use grid::Grid;
pub use input::{fetch_input, input, input_path, root};
pub use parse::ints;
pub use vec2::Vec2;

use std::fmt::Display;
use std::time::Instant;

/// Runs `f`, then prints its answer with how long it took.
pub fn timed<T: Display>(label: &str, f: impl FnOnce() -> T) {
    let start = Instant::now();
    let answer = f();
    println!("{label}: {answer}  ({:.2?})", start.elapsed());
}
