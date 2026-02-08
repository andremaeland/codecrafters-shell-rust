#[allow(unused_imports)]
use std::io::{self, Write};

use clap::Parser;

/// Simple program to greet a person
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {}

fn main() {
    let args = Args::parse();

    print!("$ ");
}
