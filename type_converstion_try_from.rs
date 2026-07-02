/*
- TryFrom and TryInto is used for failable conversions.
- Unlike From and Into, these two are used to allow you to gracefully handle cases where a conversion might fail.

- TryInto<U> for T is auto-implemented when TryFrom<T> for U exists
- Always prefer implementing TryFrom as it automatically enable TryInto
- Used for conversions that might fail
- TryInto is useful in generic functions to give more flexibility to the caller
 */
use std::convert::TryFrom;

#[derive(Debug)]
struct Circle {
    radius: f32
}

// When you implement From trait, Rust automatically implements its counterpart which is called 'Into'
impl TryFrom<u32> for Circle {
    type Error = &'static str;

    fn try_from(value: f32) -> Result<Self, Self::Error> {
        if value >= 0.0 {
            Ok(Circle { radius: value })
        } else {
            Err("Circle cannot have a negative radius")
        }
    }
}

fn main() {
    let circle = Circle::try_from(0.3).unwrap();
    println!("{:?}", circle);

    let circle2: Circle = Circle::try_from(-2.3).unwrap();  // panics
    println!("{:?}", circle2);
}