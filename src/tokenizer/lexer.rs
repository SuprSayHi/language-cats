use std::{fs::File, io::{self, BufRead, BufReader}};
use crate::tokenizer::{token::Token, token_type::TokenType};

pub fn parse_tokens(file: File) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();

    let reader = BufReader::new(file);
    
    for (line_number, line) in reader.lines().enumerate() {
        for (char_number, character) in line.unwrap().chars().enumerate() {
            let token = Token::new(String::from(character), line_number, char_number, TokenType::VALUE);
            tokens.push(token);
        }
    }

    tokens
}
