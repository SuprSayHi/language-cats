use crate::tokenizer::token_type::TokenType;

#[derive(Debug)]
pub struct Token {
    pub value: String,
    pub line_number: usize,
    pub char_number: usize,
    pub token_type: TokenType,
}

impl Token {
    pub fn new(value: String, line_number: usize, char_number: usize, token_type: TokenType) -> Self {
        Token { value, line_number, char_number, token_type }
    }
}
