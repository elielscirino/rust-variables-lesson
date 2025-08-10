const Z_VALUE: u32 = 10 * 10;
// let z = 20;

fn main() {
    let x = 5;
    let mut y = 6;

    println!("The value of x is {x} and the value of y is {y}.");
    println!("x is immutable, so we cannot change it.");
    // x = 10;
    
    println!("y is mutable, so we can change it.");
    println!("The value of y is: {y}.");

    y = 10;

    println!("The value of y is now: {y}.");

    println!("Z_VALUE is a constant, so we cannot change it.");
    println!("The value of Z_VALUE is: {Z_VALUE}.");

    // Shadowing
    let x = x + 1;
    println!("The value of x after shadowing is: {x}.");

    {
        let x = x * 2;
        println!("The value of x in the inner scope is: {x}.");
    }

    println!("The value of x after the inner scope is still: {x}.");

    let x = "Hello, world!";
    println!("The value of x after shadowing to a string is: {x}.");
}
