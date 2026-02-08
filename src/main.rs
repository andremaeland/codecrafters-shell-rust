#[allow(unused_imports)]
use std::io::{self, Write};
use std::{
    env,
    io::{Stdin, stdin},
};

fn main() {
    print!("$ ");

    let mut command = String::new();
    let stdin = stdin();

    stdin.read_line(&mut command).unwrap();

    println!("{} command not found", command);
}
