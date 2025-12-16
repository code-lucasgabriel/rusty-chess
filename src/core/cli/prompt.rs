use std::io::{self, Write};

pub fn get() -> String {
    let mut input_text = String::new();

    print!("> Next move: ");
    io::stdout().flush();


    io::stdin()
        .read_line(&mut input_text)
        .expect("Coudn't read line!");

    return input_text;
}