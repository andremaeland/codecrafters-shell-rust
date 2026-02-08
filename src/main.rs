use std::io::stdin;
#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    println!("$ ");

    let mut command = String::new();
    let stdin = stdin();

    stdin.read_line(&mut command).unwrap();

    println!("{} command not found", command);
}
