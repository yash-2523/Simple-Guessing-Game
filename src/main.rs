use rand::{prelude::*, rng};
use std::io;

fn main() {
    let fruits:[&'static str; 5] = ["apple", "banana", "grapes", "cherry", "lychee"];

    let mut rng = rng();

    let index = rng.random_range(0..fruits.len());

    println!("{}", index);

    
    loop {
        println!("Enter your guess");
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");
        

        input = input.trim().to_string();
        // println!("You Entered {}", input);
        match fruits[index] {
            x if x != input => println!("Incorrect guess Retry!"),
            _=> {
                println!("You are the Winner!");
                break;
            },
        }      
    }
}
