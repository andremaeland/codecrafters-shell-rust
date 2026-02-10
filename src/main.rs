use std::env::{self, Vars};
use std::ffi::OsStr;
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
                    } else {
                        match check_for_command_in_path(second_input) {
                            Some(full_path) => {
                                println!("{} is {}", second_input, full_path);
                            }
                            None => {
                                println!("{}: not found", second_input);
                            }
                        }
                    }
                }
            }
        } else {
            match check_for_command_in_path(input_command) {
                Some(_) => {
                    let child = Command::new(input_command)
                        .args(input_rest)
                        .spawn()
                        .unwrap()
                        .wait();
                }
                _ => {
                    println!("{}: not found", input_command);
                }
            }
        }
    }
}

fn check_for_command_in_path(command: &str) -> Option<String> {
    if let Some(paths) = env::var_os("PATH") {
        for path in env::split_paths(&paths) {
            let full_path = path.join(command);

            for entry in path.read_dir().unwrap() {
                let entry = entry.unwrap();

                if entry.file_name() == command {
                    let file_meta = full_path.metadata().unwrap();

                    let file_permissions_mode = file_meta.permissions().mode();
                    let is_any_executable = (file_permissions_mode & 0o111) != 0;

                    if is_any_executable {
                        return Some(full_path.to_str().unwrap().to_string());
                    }
                }
            }
        }

        None
    } else {
        None
    }
}
