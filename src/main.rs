use std::env::{self, Vars};
use std::ffi::OsStr;
use std::fmt::format;
use std::fs::{self, DirEntry};
use std::io::stdin;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};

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
        match command {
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

fn main() -> anyhow::Result<()> {
    let executables_in_path = get_external_executables_in_path()?;
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut user_input = String::new();
        let stdin = stdin();

        stdin.read_line(&mut user_input)?;

        if let Some(user_command) = UserCommand::parse_user_input(&user_input) {
            let builtint_command = BuiltinCommand::from_str(&user_command.cmd);

            if let Some(command) = builtint_command {
                let args = user_command.args.join(" ");

                match command {
                    BuiltinCommand::Exit => std::process::exit(0),
                    BuiltinCommand::Echo => println!("{}", args),
                    BuiltinCommand::Type => {
                        if let Some(command) = BuiltinCommand::from_str(&args) {
                            println!("{} is a shell builtin", command.to_str())
                        } else {
                            let second_command = user_command.args.first().unwrap();
                            match search_for_executable(&executables_in_path, second_command) {
                                Some(v) => println!("{} is {}", second_command, v.display()),
                                None => println!("{}: not found", second_command),
                            }
                        }
                    }
                }
            } else {
                match search_for_executable(&executables_in_path, user_command.cmd) {
                    Some(_) => {
                        let _ = Command::new(user_command.cmd)
                            .args(user_command.args)
                            .spawn()
                            .unwrap()
                            .wait();
                    }
                    None => println!("{}: command not found", user_command.cmd),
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

fn search_for_executable(executables: &Vec<DirEntry>, search: &str) -> Option<PathBuf> {
    let executable = executables
        .into_iter()
        .find(|entry| entry.file_name() == search && is_executable(entry))?;

    let full_path = executable.path();

    Some(full_path)
}

fn is_executable(entry: &DirEntry) -> bool {
    if let Ok(meta_data) = entry.metadata() {
        let file_permissions_mode = meta_data.permissions().mode();
        let is_any_executable = (file_permissions_mode & 0o111) != 0;

        return is_any_executable;
    }
    false
}
// let file_meta = full_path.metadata().unwrap();
//
// let file_permissions_mode = file_meta.permissions().mode();
// let is_any_executable = (file_permissions_mode & 0o111) != 0;
//
// if is_any_executable {
//     return Ok(full_path.to_str().unwrap().to_string());
// }

fn get_external_executables_in_path() -> anyhow::Result<Vec<DirEntry>> {
    let mut executables: Vec<DirEntry> = Vec::new();

    if let Some(paths) = env::var_os("PATH") {
        for path in env::split_paths(&paths) {
            if path.is_dir() {
                for entry in path
                    .read_dir()
                    .context(format!("Failed to read directory in {}", path.display()))?
                {
                    let entry = entry?;

                    executables.push(entry);
                }
            }
        }
    }
    Ok(executables)
}

struct UserCommand<'a> {
    cmd: &'a str,
    args: Vec<&'a str>,
}

impl<'a> UserCommand<'a> {
    fn parse_user_input(input: &'a str) -> Option<Self> {
        let input_trimmed = input.trim();
        let mut input_iter = input_trimmed.split_whitespace();

        let first = input_iter.next()?;

        let rest: Vec<&str> = input_iter.collect();

        let user_command = Self {
            cmd: first,
            args: rest,
        };

        Some(user_command)
    }
}
