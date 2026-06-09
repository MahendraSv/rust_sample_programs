use std::env;
use std::fs::File;
use std::io::{Read};
fn main() {
    let args: Vec<String> = env::args().collect();
    println!("{:?}", args);

    if args.len() != 2 {
        println!("File name is mandatory. Use like cargo run <file_name>");
        return;
    }

    let file_path = &args[1];
    let mut file = match File::open(file_path) {
        Ok(file) => file,
        Err(err) => {
            println!("Unable to open file {file_path} Error: {err}");
            return;
        }
    };

    let mut contents = String::new();
    if let Err(err) = file.read_to_string(&mut contents) {
        println!("Unable to read file {file_path} Error: {err}");
        return;
    }

    let word_count = contents.split_whitespace().count();
    println!("Word Count:: {}", word_count);
}