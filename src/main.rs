#[allow(unused_imports)]
use std::io::{self, Write};
use std::{io::stdin, os::unix::process};

enum Command {
    Exit,
    Echo(String),
    Unknown(String),
}

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        let stdin = stdin();

        stdin.read_line(&mut command).unwrap();

        let inputs: Vec<String> = command.split_whitespace().map(|v| v.to_string()).collect();

        let mut input_iter = inputs.into_iter();
        let input_command = input_iter.next().unwrap();

        let input_rest: Vec<String> = input_iter.collect();

        let mut commands: Vec<Command> = Vec::new();
        if input_command.starts_with("exit") {
            commands.push(Command::Exit)
        } else if input_command.starts_with("echo") {
            commands.push(Command::Echo(input_rest.join(" ")))
        } else {
            commands.push(Command::Unknown(input_command));
        }

        for command in commands {
            match command {
                Command::Exit => std::process::exit(0),
                Command::Echo(v) => println!("{}", v),
                Command::Unknown(v) => println!("{}: command not found", v),
            }
        }
    }
}
