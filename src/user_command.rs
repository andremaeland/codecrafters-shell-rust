pub struct UserCommand<'a> {
    pub cmd: &'a str,
    pub args: Vec<&'a str>,
}

impl<'a> UserCommand<'a> {
    pub fn parse_user_input(input: &'a str) -> Option<Self> {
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
