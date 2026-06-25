// Check whether the given string is a palindrome or not
// racecar,

mod utils;

fn main() {
    println!(":: Palindrome Checker ::");
    let mut input = utils::read_input("Enter a string: ");

    let cleaned_input = clean_string(&input);

    if cleaned_input.is_empty() {
        println!("String can not be empty.");
        return;
    }

    if is_palindrome(&cleaned_input) {
        println!("{} is a palindrome", input);
    } else {
        println!("{} is NOT a palindrome", input);
    }
}

// Removes non-alphanumeric characters and converts to lowercase.
fn clean_string(input: &str) -> String {
    input
        .chars()
        .filter(|c| c.is_alphanumeric())    // keep only letters and numbers
        .map(|c| c.to_lowercase().to_string())  // convert to lowercase
        .collect()
}

fn is_palindrome(s: &str) -> bool {
    s == s.chars().rev().collect::<String>()
}