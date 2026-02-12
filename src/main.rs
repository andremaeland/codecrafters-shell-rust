use std::env::{self, home_dir};
use std::ffi::OsStr;
use std::fs::DirEntry;
use std::io::stdin;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::str::FromStr;

use anyhow::Context;
use codecrafters_shell::builtin_commands::BuiltinCommand;
use codecrafters_shell::executeables::{get_external_executables_in_path, search_for_executable};
use codecrafters_shell::user_command::UserCommand;

fn main() -> anyhow::Result<()> {
    let executables_in_path = get_external_executables_in_path()?;
    loop {
        print!("$ ");
        io::stdout().flush().context("failed to flush")?;

        let mut user_input = String::new();
        let stdin = stdin();

        stdin.read_line(&mut user_input)?;

        if let Some(user_command) = UserCommand::parse_user_input(&user_input) {
            let builtint_command = BuiltinCommand::from_str(user_command.cmd);

            if let Ok(command) = builtint_command {
                match command {
                    BuiltinCommand::Exit => std::process::exit(0),
                    BuiltinCommand::Echo => {
                        let args = user_command.args.join(" ");
                        println!("{}", args)
                    }
                    BuiltinCommand::Type => {
                        let second_command = user_command.args.first().unwrap();
                        handle_builtin_type(second_command, &executables_in_path);
                    }
                    BuiltinCommand::Pwd => handle_builtin_pwd(),
                    BuiltinCommand::Cd => {
                        let second_command = user_command.args.first().unwrap();
                        handle_builtin_cd(second_command)
                    }
                }
            } else {
                match search_for_executable(&executables_in_path, user_command.cmd) {
                    Some(_) => {
                        let _ = Command::new(user_command.cmd)
                            .args(&user_command.args)
                            .spawn()
                            .context(format!(
                                "failed to spawn with command: {} - args: {}",
                                user_command.cmd,
                                user_command.args.join("")
                            ))?
                            .wait();
                    }
                    None => println!("{}: command not found", user_command.cmd),
                }
            }
        }
    }
}

fn handle_builtin_type(second_command: &str, executables_in_path: &[DirEntry]) {
    if let Ok(command) = BuiltinCommand::from_str(second_command) {
        println!("{} is a shell builtin", command)
    } else {
        match search_for_executable(executables_in_path, second_command) {
            Some(v) => println!("{} is {}", second_command, v.display()),
            None => println!("{}: not found", second_command),
        }
    }
}

fn handle_builtin_pwd() {
    if let Ok(path) = env::current_dir() {
        println!("{}", path.display())
    }
}

fn handle_builtin_cd(args: &str) {
    let path = parse_path_from_args(args);

    if env::set_current_dir(&path).is_err() {
        println!("cd: {}: No such file or directory", path.display());
    };
}

fn parse_path_from_args(args: &str) -> PathBuf {
    let path = Path::new(args);

    if path.starts_with("~")
        && let Some(home) = env::home_dir()
    {
        return home;
    }

    path.to_path_buf()
}
