#![allow(unused)]

fn main() {
    // Scalar types
    // - single value
    // - building blocks fro more complex data
    // Integers
    // Signed integers
    // in
    // -(2**(n-1)) ~ 2**(n-1) - 1

    let i0: i8 = 0; // - 2**(8 - 1) ~ 2**(8 - 1) - 1
    let i1: i16 = 1;
    let i2: i32 = 1;
    let i3: i64 = 1;
    let i4: i128 = 1;
    let i5: isize = 1;

    // Unsigned integers
    // 0 ~ 2**n - 1
    let u0: u8 = 0; // 0 ~ 2**8 - 1 = 255
    let u1: u16 = 1; // 0 ~ 2**16 - 1 = 65535
    let u2: u32 = 1; // 0 ~ 2**32 - 1 = 4294967295
    let u3: u64 = 1; // 0 ~ 2**64 - 1 = 18446744073709551615
    let u4: u128 = 1; // 0 ~ 2**128 - 1 = 340282366920938463463374607431768211455
    let u5: usize = 1; // 0 ~ 2**usize - 1 = 18446744073709551615


    // Floats
    let f0: f32 = 0.01;
    let f1: f64 = 0.01;
    // Boolean
    let b0: bool = true;
    let b1: bool = false;
    //Characters
    let c0: char = 'a'; // single quote is a character literal
    let c1: char = 'b';
    let c2: char = 'c';
    let c3: char = 'd';
    let c4: char = 'e';
    let c5: char = 'f';
    
    // Type conversion
    let i: i32 = 1;
    let u: u32 = i as u32;

    // singed integer to unsigned integer
    let i: i32 = 1;
    let u: u32 = i as u32;
    let x: u32 = u + (i as u32);
    
    // Min and max
    let min_i: i32 = i32::MIN;
    let max_i: i32 = i32::MAX;

    println!("min_i: {min_i}");
    println!("max_i: {max_i}");

    let min_char: char = char::MIN;
    let max_char: char = char::MAX;
    println!("min_char: {min_char}");
    println!("max_char: {max_char}");

    // Overflow
    // let mut x: i8 = 127;
    // x += 1;
    // println!("x: {x}");
    // let mut u: u32 = u32::MAX;
    // u += 1;
    // println!("u: {u}");

    // checked_add
    // wrapping_add
    u32::checked_add(u32::MAX, 1);
    println!("checked_add: {:?}", u);

    let i = u32::checked_add(1,1);
    println!("checked_add 1+1: {:?}", i);

    let u: Option<u32> = u32::checked_add(u32::MAX, 1);
    println!("checked_add: {:?}", u);

    let u = u32::wrapping_add(u32::MAX, 1);
    println!("wrapping_add: {:?}", u);

}
