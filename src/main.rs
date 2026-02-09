use std::env;
use std::io::stdin;
use std::io::{self, Write};

enum Command {
    Exit,
    Echo,
    Type,
}

impl Command {
    fn from_str(command: &str) -> Option<Self> {
        match command.trim() {
            "exit" => Some(Self::Exit),
            "echo" => Some(Self::Echo),
            "type" => Some(Self::Type),
            _ => None,
        }
    }
    fn to_str(&self) -> &str {
        match self {
            Command::Exit => "exit",
            Command::Echo => "echo",
            Command::Type => "type",
        }
    }
}

fn main() {
    let args = env::args();
    let mut args_iter = args.into_iter();

    let _ = args_iter.next();

    if let Some(path) = args_iter.next() {
        println!("second {}", path);
    }

    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        let stdin = stdin();

        stdin.read_line(&mut command).unwrap();

        let inputs: Vec<&str> = command.split_whitespace().collect();

        let mut input_iter = inputs.into_iter();
        let input_command = input_iter.next().unwrap();

        let current_command = Command::from_str(input_command);

        if let Some(command) = current_command {
            let input_rest: Vec<&str> = input_iter.collect();
            let input_rest_string = input_rest.join(" ");

            match command {
                Command::Exit => std::process::exit(0),
                Command::Echo => println!("{}", input_rest_string),
                Command::Type => {
                    let mut rest_iter = input_rest.into_iter();
                    let second_input = rest_iter.next().unwrap();
                    if let Some(command) = Command::from_str(second_input) {
                        println!("{} is a shell builtin", command.to_str())
                    } else {
                        println!("{}: not found", second_input)
                    }
                }
            }
        } else {
            println!("{}: command not found", input_command);
        };
    }
}

// fn handle_type_execute() {}
