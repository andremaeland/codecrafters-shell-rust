use std::env::{self, Vars};
use std::fmt::format;
use std::fs::{self, DirEntry};
use std::io::stdin;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use anyhow::{Context, Ok};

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

fn main() -> anyhow::Result<()> {
    // let _ = args_iter.next();
    //
    // if let Some(path) = args_iter.next()
    //     && path.starts_with("Path=")
    //     && let Some((_, paths)) = path.split_once('=')
    // {
    //     for directory in paths.split(':') {
    //         println!("Directory: {}", directory);
    //     }
    // }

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
                        let _ = check_for_command_in_path(second_input);
                    }
                }
            }
        } else {
            println!("{}: command not found", input_command);
        };
    }
}

fn check_for_command_in_path(command: &str) -> anyhow::Result<()> {
    let mut vars = env::vars();

    if let Some((_, paths)) = vars.find(|(key, _)| key.starts_with("PATH")) {
        let directories: Vec<&str> = paths.split(":").collect();

        for directory in directories {
            let path = Path::new(directory);

            if path.is_dir() {
                for entry in fs::read_dir(path).context("reading directory")? {
                    let entry = entry?;

                    let file_name = entry.file_name();
                    let file_meta = entry
                        .metadata()
                        .context(format!("Unable to read metadata from {:?} ", file_name))?;

                    let file_permissions_mode = file_meta.permissions().mode();

                    let is_any_executable = (file_permissions_mode & 0o111) != 0;

                    if file_name == command && is_any_executable {
                        println!("{} is {}", command, entry.path().to_str().unwrap())
                    }
                }
            }
        }
    };
    Ok(())
}
