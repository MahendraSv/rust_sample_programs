// A CLI program for basic arithmetic operations
mod utils;

fn main() {
    println!(":: Simple Calculator ::");
    println!("Available operations: +, -. *, /");

    let input = utils::read_input("Enter your expression (e.g., 2 + 6): ");
    let tokens: Vec<&str> = input.trim().split_whitespace().collect();

    if tokens.len() != 3 {
        println!("Invalid input. Please use the specified formant.");
        return;
    }

    let num1: f64 = match tokens[0].parse() {
        Ok(n) => n,
        Err(_) => {
            println!("Invalid first number.");
            return;
        }
    };

    let operator = tokens[1];

    let num2: f64 = match tokens[2].parse() {
        Ok(n) => n,
        Err(_) => {
            println!("Invalid second number.");
            return;
        }
    };

    let result = match operator {
        "+" => num1 + num2,
        "-" => num1 - num2,
        "*" => num1 * num2,
        "/" => {
            if num2 == 0.0 {
                println!("You can't divide by 0");
                std::process::exit(1);
            }
            num1 / num2
        },
        _ => {
            println!("Invalid Operator. Use +, -, *, or /.");
            return;
        }
    };

    println!("Result: {}", result);
}