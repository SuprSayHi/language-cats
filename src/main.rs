use std::fs::File;
use std::env;



fn main() {
    let args: Vec<String> = env::args().collect();
    if (args.len() == 1 || args.len() > 2) {
        println!("Incorrect Usage!!! {this_file} {filename}");
    }

    let filepath = args.get(1).expect("Incorrect Usage");

    let file = File::open(filepath);
    
}
