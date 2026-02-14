use std::env::{self};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::str::FromStr;
use std::{fs::DirEntry, io::stdin};

use anyhow::Context;
use codecrafters_shell::builtin_commands::BuiltinCommand;
use codecrafters_shell::executeables::{get_external_executables_in_path, search_for_executable};
use codecrafters_shell::user_command::UserCommand;
use nom::branch::alt;
use nom::bytes::complete::{take_until, take_while, take_while1};
use nom::bytes::is_not;
use nom::character::complete::{char, space0, space1};
use nom::combinator::{map, recognize};
use nom::multi::{many0, many1, separated_list1};
use nom::sequence::{delimited, preceded};
use nom::{IResult, Parser};

use nom::multi::fold;

fn main() -> anyhow::Result<()> {
    let executables = get_external_executables_in_path()?;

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
                        handle_builtin_echo(user_command.args);
                    }
                    BuiltinCommand::Type => {
                        handle_builtin_type(user_command.args, &executables);
                    }
                    BuiltinCommand::Pwd => handle_builtin_pwd(),
                    BuiltinCommand::Cd => handle_builtin_cd(user_command.args),
                }
            } else {
                let _ = maybe_run_executable(&executables, user_command);
            }
        }
    }
}

fn maybe_run_executable(executables: &[DirEntry], user_command: UserCommand) -> anyhow::Result<()> {
    let command = user_command.cmd;

    match search_for_executable(executables, command) {
        Some(_) => {
            if let Some(args_str) = user_command.args {
                let args = args_str.split_whitespace().collect::<Vec<&str>>();
                let _ = Command::new(user_command.cmd)
                    .args(args)
                    .spawn()
                    .context(format!(
                        "failed to spawn with command: {} - args: {}",
                        command, args_str
                    ))?
                    .wait();
            }
        }
        None => println!("{}: command not found", user_command.cmd),
    }
    Ok(())
}
fn handle_builtin_echo(args: Option<&str>) {
    if let Some(args) = args {
        match parse_args_command(args) {
            Ok((input, found)) => {
                println!("found: {:}", found.join(" "));
            }
            Err(err) => {
                println!("err: {:?}", err)
            }
        }

        println!("{}", args);
    }
}

fn handle_builtin_type(args: Option<&str>, executables_in_path: &[DirEntry]) {
    if let Some(args) = args {
        if let Ok(command) = BuiltinCommand::from_str(args) {
            println!("{} is a shell builtin", command)
        } else {
            match search_for_executable(executables_in_path, args) {
                Some(full_path) => println!("{} is {}", args, full_path.display()),
                None => println!("{}: not found", args),
            }
        }
    }
}

fn handle_builtin_pwd() {
    if let Ok(path) = env::current_dir() {
        println!("{}", path.display())
    }
}

fn handle_builtin_cd(args: Option<&str>) {
    if let Some(args) = args {
        let path = parse_path_from_args(args);

        if env::set_current_dir(&path).is_err() {
            println!("cd: {}: No such file or directory", path.display());
        };
    }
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

fn single_quoted(input: &str) -> IResult<&str, &str> {
    delimited(char('\''), take_while(|c| c != '\''), char('\'')).parse(input)
}

fn unquoted(input: &str) -> IResult<&str, &str> {
    take_while1(|c: char| c != '\'' && !c.is_whitespace()).parse(input)
}

fn fragment(input: &str) -> IResult<&str, &str> {
    alt((single_quoted, unquoted)).parse(input)
}

fn word(input: &str) -> IResult<&str, String> {
    map(many1(fragment), |parts: Vec<&str>| parts.concat()).parse(input)
}

fn parse_args_command(input: &str) -> IResult<&str, Vec<String>> {
    separated_list1(space1, word).parse(input)
}
