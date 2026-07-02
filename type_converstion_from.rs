/*
From & Into - The fundamental conversions
- Into<U> for T is auto-implemented when From<T> for U exists
- From<T> for T has a blanket implementation that compiles to a no-op (zero cost)
- Always prefer implementing From as it automatically enables Into
- Used for lossless, infallible conversions
- Useful for error handling. The ? operator automatically converts between error types via From
- Into is very useful as a trait bound on generic function arguments, e.g. when a function should
  be able to take any argument that is convertible into a String, it should take a T:Into<String>
 */

use std::f32::consts::PI;

#[derive(Debug)]
struct Circle {
    radius: f32
}

// When you implement From trait, Rust automatically implements its counterpart which is called 'Into'
impl From<u32> for Circle {
    fn from(value: u32) -> Self {
        Circle {
            radius: value as f32
        }
    }
}

// This generic function takes the ownership of a Circle and returns its area
fn circle_area<T: Into<Circle>>(circle: T) -> f32 {
    let circle = circle.into();
    circle.radius.powi(2) * PI
}

fn main() {
    let c = Circle { radius: 1.5 };
    println!("{:?}", c);

    let circle = Circle::from(1);
    println!("{:?}", circle);

    let circle2: Circle = 2.into();
    println!("{:?}", circle2);

    let circle3 = Into::<Circle>::into(3);
    println!("{:?}", circle3);

    let r1 = circle_area(circle2);
    println!("Radius {}", r1);

    let r2 = circle_area(5);
    println!("Radius {}", r2);
}