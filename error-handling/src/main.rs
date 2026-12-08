use std::{
    error::Error,
    fs::{self, File},
    io::{self, ErrorKind, Read},
    net::IpAddr,
};

pub struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Guess {
        // if many functions had requirement of value being in range of 1 to 100
        // in order to protect from invariance instead of manually check in every function call
        // just make the invariance impossible by returning early and branching
        if value < 1 || value > 100 {
            panic!("Guess value must be between 1 and 100, got {value}.")
        }

        Guess { value }
    }

    pub fn value(&self) -> i32 {
        self.value
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let greeting_file_result = File::open("hello.txt");

    let _greeting_file = match greeting_file_result {
        Ok(file) => file,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(fc) => fc,
                Err(e) => panic!("Problem creating the file: {e:?}"),
            },
            _ => {
                panic!("Problem opening the file: {error:?}");
            }
        },
    };

    // via closures (similar to C++ lambdas but with implicit captures)
    let _greeting_file_2 = File::open("hello.txt").unwrap_or_else(|error| {
        if error.kind() == ErrorKind::NotFound {
            File::create("hello.txt").unwrap_or_else(|error| {
                panic!("Problem creating the file: {error:?}");
            })
        } else {
            panic!("Problem opening the file: {error:?}");
        }
    });

    // shortcuts for panic on error
    let _greeting_file_3 = File::open("hello.txt").unwrap();
    // expect is the same as unwrap but with custom error message
    let _greeting_file_4 =
        File::open("hello.txt").expect("hello.txt should be included in this project");

    // ？ operator only compatible with functions are compatible with the value of the ?
    // in main function's case this is not compatible and will not compile
    // let greeting_file = File::open("hello.txt")?;

    // just unwrap all since its just me trying stuff out :D
    let username_v1 = read_username_from_file_v1().unwrap();
    let username_v2 = read_username_from_file_v2().unwrap();
    let username_v3 = read_username_from_file_v3().unwrap();
    let username_v4 = read_username_from_file_v4().unwrap();

    println!(
        "{} {} {} {}",
        username_v1, username_v2, username_v3, username_v4,
    );

    println!(
        "last char of first line is {}",
        last_char_of_first_line("hi").unwrap()
    );

    // using expect in a hard coded value is perfectly fine
    // since the compiler does not understand what are valid ip addresses
    let home: IpAddr = "127.0.0.1"
        .parse()
        .expect("Hardcoded IP address should be valid");
    println!("home ip address is: {home}");

    // main function can return Result<(), E>
    // Box<dyn Error> is a trait object
    let _greeting_file = File::open("hello.txt")?;
    Ok(())
}

fn read_username_from_file_v1() -> Result<String, io::Error> {
    let username_file_result = File::open("hello.txt");

    let mut username_file = match username_file_result {
        Ok(file) => file,
        Err(e) => return Err(e),
    };

    let mut username = String::new();
    match username_file.read_to_string(&mut username) {
        Ok(_) => Ok(username),
        Err(e) => Err(e),
    }
}

// the ? operator shortcut
fn read_username_from_file_v2() -> Result<String, io::Error> {
    let mut username_file = File::open("hello.txt")?;
    let mut username = String::new();
    username_file.read_to_string(&mut username)?;
    Ok(username)
}

// chaining method calls with ? and .
fn read_username_from_file_v3() -> Result<String, io::Error> {
    let mut username = String::new();
    File::open("hello.txt")?.read_to_string(&mut username)?;

    Ok(username)
}

fn read_username_from_file_v4() -> Result<String, io::Error> {
    fs::read_to_string("hello.txt")
}

// ? operator can also be used with Option enums
fn last_char_of_first_line(text: &str) -> Option<char> {
    // lines() returns an iterator over the lines of the string
    text.lines().next()?.chars().last()
}
