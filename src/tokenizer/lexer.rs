use std::{fs::File, io::{self, BufRead, BufReader}};
use crate::tokenizer::{token::Token, token_type::TokenType};



pub fn parse_tokens(file: File) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();

    let reader = BufReader::new(file);

    let mut encoding_int = false;
    let mut encoding_word = false;
    let mut started_encoding_at: usize = 0;
    let mut token_type: TokenType = TokenType::VALUE;
    let mut value = String::new();

    let mut push_token = 
        |value: &mut String, line_number: usize, char_number: usize, token_type: TokenType| 
    {
            let token = Token::new(value.clone(), line_number, char_number, token_type);
            tokens.push(token);

            value.clear();
    };
    
    for (line_number, line) in reader.lines().enumerate() {
        for (char_number, character) in line.unwrap().chars().enumerate() {
            match character {
                ' ' => {
                    push_token(&mut value, line_number, char_number, token_type);
                    encoding_word = false;
                    encoding_int = false;
                }
                ch if ch.is_ascii_alphabetic() => {
                    if encoding_int {
                        push_token(&mut value, line_number, started_encoding_at, token_type);
                        encoding_word = true;
                        encoding_int = false;
                        token_type = TokenType::VALUE;
                        value.push(ch);
                    }
                    else {
                        encoding_word = true;
                        token_type = TokenType::VALUE;
                        started_encoding_at = char_number;
                        value.push(ch);
                    }
                },
                ch if ch.is_ascii_digit() => {
                    if encoding_word {
                        push_token(&mut value, line_number, started_encoding_at, token_type);
                        encoding_word = false;
                        encoding_int = true;
                        token_type = TokenType::NUMBER;
                        value.push(ch);
                    }
                    else {
                        encoding_int = true;
                        token_type = TokenType::NUMBER;
                        started_encoding_at = char_number;
                        value.push(ch);
                    }
                },
                _ => println!("Nothing")
            }
        }

        push_token(&mut value, line_number, started_encoding_at, TokenType::VALUE);
        encoding_word = false;
        encoding_int = false;
        token_type = TokenType::VALUE;

    }

    tokens
}
