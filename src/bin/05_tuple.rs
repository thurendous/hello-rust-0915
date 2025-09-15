#![allow(unused)]

fn main() {
    // Tuple
    let t: (bool, u32, char) = (true, 1, 'c');
    println!("t: {:?}", t);

    // Destructure
    let (a, b, c) = t;
    println!("a: {:?}, b: {:?}, c: {:?}", a, b, c);
    // ignore with _
    let (_, b, c) = t;
    println!("b: {:?}, c: {:?}", b, c);
    // Empty tuple - unit type
    let t = ();

    // Nested tuple
    let nested = ((1, 'a'), (3, 'b', 1u32, true));
    let ((a, b), (c, d, e, f)) = nested;
    println!("a: {:?}, b: {:?}, c: {:?}, d: {:?}, e: {:?}, f: {:?}", a, b, c, d, e, f);

    println!("nested tuple: {} {}", nested.0.1, nested.1.3);
}
