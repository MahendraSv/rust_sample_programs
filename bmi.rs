// BMI = weight(kgs) / height * height (kgs)
// BMI < 18.5 - Under weight
// BMI 18.5 - 24.9 - Normal
// BMI 25 - 29.9 - Over Weight
// BMI >= 30 - Obesity

mod utils;

fn main() {
    println!(":: BMI Calculator ::");

    let weight: f64 = match utils::read_float("Enter your weight in Kilograms (kg): ") {
        None => 0.0,
        Some(value) => value
    };
    let height: f64 = match utils::read_float("Enter your height in meters (m): ") {
        None => 0.0,
        Some(value) => value
    };

    if height == 0.0 {
        println!("Height cannot be zero.");
        return;
    }

    let bmi = weight / (height * height);

    if bmi < 18.5 {
        println!("Underweight");
    } else if bmi < 25.0 {
        println!("Normal");
    } else if bmi < 30.0 {
        println!("Over weight");
    } else {
        println!("Obesity");
    }
}