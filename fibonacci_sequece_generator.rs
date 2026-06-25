// Generating fibonacci numbers
// 0, 1, 1, 2, 3, 5, 8, 23, 32, 34, ...
// F(n: = F(n-1) + F(n-2)

mod utils;

fn main() {
    println!(":: Fibonacci Series Generator ::");
    let n = match utils::read_number("Enter number of terms: ") {
        None => {
            println!("Invalid Input");
            return;
        },
        Some(value) => value
    };

    if n == 0 {
        println!("Number of terms must be greater than zero.");
        return;
    }

    println!("{:?}", generate_fibonacci(n));
}

fn generate_fibonacci(n: u32) -> Vec<u64> {
    let mut fibonacci = Vec::new();

    if n >= 1 {
        fibonacci.push(0);
    }

    if n >= 2 {
        fibonacci.push(1);
    }

    for i in 2..n {
        let next = fibonacci[i as usize - 1] + fibonacci[i as usize - 2];
        fibonacci.push(next);
    }
    fibonacci
}
