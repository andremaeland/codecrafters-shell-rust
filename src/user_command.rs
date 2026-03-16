pub struct UserCommand<'a> {
    pub cmd: &'a str,
    pub args: Option<&'a str>,
}

impl<'a> UserCommand<'a> {
    pub fn parse_user_input(input: &'a str) -> Option<Self> {
        let input_trimmed = input.trim();
        let mut input_iter = input_trimmed.split_whitespace();

        let cmd = input_iter.next()?;

        let rest = input_iter.next();

        Some(Self { cmd, args: rest })
    }
}
