use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

use guessing_game::guessing_game::Guess;

fn main() {
    let secret_number = rand::rng().random_range(1..=100);
    println!("The secret number is: {secret_number}");

    println!("Guess the number!");

    loop {
        println!("Please input your guess");

        let mut guess = String::new();
        // let mut guess = "rust".to_string();

        let t = io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        println!("You guessed: {guess}");
        println!("T: {t}");

        let guess: i32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        // use our new valid object
        let guess = Guess::new(guess);

        let _t = match guess.value().cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        };
    }

    // println! shenanegans
    let x = 5;
    let y = 10;
    println!("x = {x} and y + 2 = {}", y + 2);
}
