use std::fs::File;
use std::env;

use crate::tokenizer::lexer;


mod tokenizer;


fn main() {
    let args: Vec<String> = env::args().collect();

    // Making sure there are the right number of arguments(should be 2)
    if args.len() != 2{
        eprintln!("Incorrect Usage!!! ");
        return;
    }


    // Making sure its a .cat file
    let filepath = args.get(1).expect("Entered an invalid String type! Rename the file!");
    if !filepath.ends_with(".cat") {
        eprintln!("This only works with .cat files!!!");
        return;
    }

    // Opening the file 
    let file: File;
    match File::open(filepath) {
        Err(error) => {
            eprintln!("Something went wrong accessing the file: {}", error);
            return;
        },

        Ok(file_value) => {
            file = file_value
        }
    }

    // Interptering the file
    let tokens = lexer::parse_tokens(file);
    println!("{:#?}", tokens);
    
    
    
}
