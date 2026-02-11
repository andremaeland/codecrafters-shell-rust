use std::{fmt, str::FromStr};

pub enum BuiltinCommand {
    Exit,
    Echo,
    Type,
    Pwd,
}

impl FromStr for BuiltinCommand {
    type Err = ();

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match s {
            "exit" => Ok(Self::Exit),
            "echo" => Ok(Self::Echo),
            "type" => Ok(Self::Type),
            "pwd" => Ok(Self::Pwd),
            _ => Err(()),
        }
    }
}

impl fmt::Display for BuiltinCommand {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            BuiltinCommand::Exit => "exit",
            BuiltinCommand::Echo => "echo",
            BuiltinCommand::Type => "type",
            BuiltinCommand::Pwd => "pwd",
        };
        write!(f, "{}", s)
    }
}
