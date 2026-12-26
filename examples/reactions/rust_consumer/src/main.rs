//! Animate an independently authored CDML molecule through Ferrum's public Rust API.

mod methanol_animation;

use std::{error::Error, io, path::Path};

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1);
    match (arguments.next(), arguments.next()) {
        (Some(output_dir), None) => methanol_animation::run(Path::new(&output_dir)),
        _ => Err(io::Error::other("usage: ferrum-reaction-consumer <output-dir>").into()),
    }
}
