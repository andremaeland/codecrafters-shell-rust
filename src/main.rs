use std::env;
#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    let args: Vec<String> = env::args().collect();
    print!("$ ");
    if args.is_empty() {
        return;
    }
    let _first = &args[1];
    let second = &args[2];

    println!("{:?} command not found", second)
}
