use std::io::{ self, Write };

pub fn read_input(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");

    input.trim().to_string()
}

// pub fn read_usize(prompt: &str) -> Option<usize> {
//     read_input(prompt).parse::<usize>().ok()
// }

pub fn read_float(prompt: &str) -> Option<f64> {
    read_input(prompt).parse::<f64>().ok()
}

pub fn read_number(prompt: &str) -> Option<u32> {
    read_input(prompt).parse::<u32>().ok()
}

// pub fn read<T>(prompt: &str) -> Option<T> {
//     read_input(prompt).parse::<T>().ok()
// }