#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Token<'de> {
    pub origin: &'de str,
    pub kind: TokenKind,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TokenKind {
    Literal(QuoteKind),
    Word,
    WhiteSpace,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum QuoteKind {
    Single,
    Double,
}

pub struct Lexer<'de> {
    whole: &'de str,
    rest: &'de str,
}

impl<'de> Lexer<'de> {
    pub fn new(input: &'de str) -> Self {
        Self {
            whole: input,
            rest: input,
        }
    }
}

impl<'de> Iterator for Lexer<'de> {
    type Item = Result<Token<'de>, anyhow::Error>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let mut chars = self.rest.chars();
            let c = chars.next()?;
            let c_str = &self.rest[..c.len_utf8()];
            let c_onwards = self.rest;
            self.rest = chars.as_str();

            enum Started {
                SingleQuoted,
                Word,
            }

            let started = match c {
                '\'' => Started::SingleQuoted,
                'a'..='z' => Started::Word,
                c if c.is_whitespace() => continue,

                _ => todo!(),
            };

            break match started {
                Started::SingleQuoted => {
                    if let Some(end) = self.rest.find('\'') {
                        let literal = &c_onwards[..end + 1 + 1];

                        self.rest = &self.rest[end + 1..];

                        Some(Ok(Token {
                            origin: literal,
                            kind: TokenKind::Literal(QuoteKind::Single),
                        }))
                    } else {
                        Some(Err(anyhow::anyhow!("unterminated string literal")))
                    }
                }
                Started::Word => {
                    let first_non_word: usize = c_onwards
                        .find(|c: char| !c.is_ascii_lowercase())
                        .unwrap_or(c_onwards.len());

                    let word = &c_onwards[..first_non_word];

                    self.rest = &c_onwards[first_non_word..];

                    Some(Ok(Token {
                        origin: word,
                        kind: TokenKind::Word,
                    }))
                }
            };
        }
    }
}
