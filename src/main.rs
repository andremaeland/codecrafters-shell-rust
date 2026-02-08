use std::env;
#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if !args.is_empty() {
        println!("{} command not found", args[0],)
    }
}
