// Prime Number: It is a natural number greater than 1 and has no positive dividers other than 1 and itself
// Example: 2, 3, 5, 7, 11 etc.
// Not prime: 4, 6, 9 etc.

mod utils;

fn main() {
    println!(":: Prime Number Checker ::");
    let n = match utils::read_number("Enter a positive number: ") {
        Some(value) => value,
        None => {
            println!("Enter a valid number");
            return;
        }
    };

    if n <= 1 {
        println!("The number must be greater than 1.");
        return;
    }

    if is_prime(n) {
        println!("{} is a Prime Number", n);
    } else {
        println!("{} is NOT a Prime Number", n);
    }
}

fn is_prime(n: u32) -> bool {
    if n <= 1 {
        return false;
    }

    if n == 2 {
        return true;    // 2 is the ony even prime nuber
    }

    if n % 2 == 0 {
        return false;   // Eliminate even numbers greater than 2
    }

    let limit = (n as f64).sqrt() as u32 + 1;   // finding the half of the number
    for i in 3..limit {
        if n % i == 0 {
            return false;
        }
    }
    true
}