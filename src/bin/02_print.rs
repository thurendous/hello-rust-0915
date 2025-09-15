#![allow(unused)]

#[derive(Debug)]

struct Lang {
    language: String,
    version: String,
}

fn main() {
    let language = "Rust";

    println!("I'm learning {language}");

    println!("Hello, {}!", language);
    println!("Hello, {} {}!", language, language);
    println!("Hello, Rust!");

    let x = 2;
    println!("{0} x {0} = {1}", x, x * x);

    let lang = Lang {
        language: "rust".to_string(),
        version: "1.60".to_string(),
    };

    println!("{0} {1}", lang.language, lang.version);
    println!("{:?}", lang);
    println!("{:#?}", lang);
}
