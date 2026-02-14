pub struct UserCommand<'a> {
    pub cmd: &'a str,
    pub args: Option<&'a str>,
}

impl<'a> UserCommand<'a> {
    pub fn parse_user_input(input: &'a str) -> Option<Self> {
        let input_trimmed = input.trim();
        let (cmd, rest) = input_trimmed.split_once(" ")?;

        let rest = if rest.is_empty() { None } else { Some(rest) };

        Some(Self { cmd, args: rest })
    }
}
