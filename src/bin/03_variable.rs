#![allow(unused)]

fn main() {
    let x: i32 = -1;
    // this will not compile
    // x += 1;
    let mut y: i32 = -1;

    y += 1;

    println!("x: {}", x);
    println!("y: {}", y);

    let z = 123; // Rust can infer the type

    // let w: () = 123; // one way to debut the type of the variable

    const NUM: u32 = 11;

    let x: i32 = -1;

    let x: bool = true; 

    let x: char = 'x';

    let x: f32 = 1.23;

    let x: &str = "Hello, Rust!";

    let x: &[i32] = &[1, 2, 3];

    let v: Vec<_> = vec![1,2,3]; // _ means the compiler will infer the type

    println!("x: {:#?}", x);
    println!("Vec: {:?}", v);
}
