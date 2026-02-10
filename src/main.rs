use std::env::{self, Vars};
use std::fmt::format;
use std::fs::{self, DirEntry};
use std::io::stdin;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::Path;

use std::process::Command;

use anyhow::{Result, anyhow};

use anyhow::Context;

enum BuiltinCommand {
    Exit,
    Echo,
    Type,
}

impl BuiltinCommand {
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
            BuiltinCommand::Exit => "exit",
            BuiltinCommand::Echo => "echo",
            BuiltinCommand::Type => "type",
        }
    }
}

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        let stdin = stdin();

        stdin.read_line(&mut command).unwrap();

        let inputs: Vec<&str> = command.split_whitespace().collect();

        let mut input_iter = inputs.into_iter();
        let input_command = input_iter.next().unwrap();

        let current_command = BuiltinCommand::from_str(input_command);
        let input_rest: Vec<&str> = input_iter.collect();
        let input_rest_string = input_rest.join(" ");

        if let Some(command) = current_command {
            match command {
                BuiltinCommand::Exit => std::process::exit(0),
                BuiltinCommand::Echo => println!("{}", input_rest_string),
                BuiltinCommand::Type => {
                    let mut rest_iter = input_rest.into_iter();
                    let second_input = rest_iter.next().unwrap();
                    if let Some(command) = BuiltinCommand::from_str(second_input) {
                        println!("{} is a shell builtin", command.to_str())
                    } else if let Ok(full_path) = check_for_command_in_path(second_input) {
                        println!("{} is {}", second_input, full_path);
                    }
                }
            }
        } else if let Ok(full_path) = check_for_command_in_path(input_command) {
            Command::new(input_command).args(input_rest).exec();
        }
    }
}

fn check_for_command_in_path(command: &str) -> anyhow::Result<String> {
    let paths = env::var("PATH").context("Failed")?;

    let paths: Vec<&str> = paths.split(':').collect();

    for path in paths {
        let path = Path::new(path);
        let full_path = path.join(command);

        for entry in path.read_dir().context("failed to read dir")? {
            let entry = entry?;

            if entry.file_name() == command {
                let file_meta = full_path.metadata().unwrap();

                let file_permissions_mode = file_meta.permissions().mode();
                let is_any_executable = (file_permissions_mode & 0o111) != 0;

                if is_any_executable {
                    return Ok(full_path.to_str().unwrap().to_string());
                }
            }
        }
    }
    println!("{}: not found", command);

    Ok("".to_string())
}
