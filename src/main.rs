use std::io::stdin;
#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        let stdin = stdin();

        stdin.read_line(&mut command).unwrap();

        println!("{}: command not found", command.trim());
    }
}
