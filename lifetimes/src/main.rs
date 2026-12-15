use std::fmt::Display;

// the lifetime of part string slice must >= to lifetime of ImportantExcerpt
struct ImportantExcerpt<'a> {
    part: &'a str,
}

impl<'a> ImportantExcerpt<'a> {
    fn level(&self) -> i32 {
        3
    }

    fn announce_and_return_part(&self, announcement: &str) -> &str {
        println!("Attention please: {announcement}");
        self.part
    }
}

fn main() {
    let r;
    let x = 5;

    r = &x;
    println!("r: {r}");

    let string1 = String::from("abcdd");
    let string2 = "xyz";

    let result = longest(string1.as_str(), string2);
    println!("The longest string is {result}");

    let string1 = String::from("long string is long");
    {
        let string2 = String::from("xyz");
        let result = longest(string1.as_str(), string2.as_str());
        println!("The longest string is {result}");
    }

    println!(
        "The longest string v2 is {}",
        longest_v2(string1.as_str(), string2)
    );

    // this does not compile even though string1 is longer in logic
    // but we told rust compiler that the reference is the minimum lifetime between string1 and string2
    // in this case string2 is the smaller lifetime hence compiler will say string2 does not live long enough
    // due to the use in the println!("{result}")
    // let string1 = String::from("long string is long");
    // let result;
    // {
    //     let string2 = String::from("xyz");
    //     result = longest(string1.as_str(), string2.as_str());
    // }
    // println!("The longest string is {result}");

    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().unwrap();
    let i = ImportantExcerpt {
        part: first_sentence,
    };

    println!("first sentence: {}", i.part);
    println!("level: {}", i.level());
    let announcement = String::from("this is an announcement");
    let _ = i.announce_and_return_part(announcement.as_str());

    let first_word = first_word(&novel);
    println!("first word: {first_word}");

    // static lifetimes means the reference lives the entire duration of the program
    // all string literals have the static lifetime
    let s: &'static str = "I have a static lifetime.";
    println!("{s}");

    let result = longest_with_an_announcement(string1.as_str(), string2, announcement.as_str());
    println!(
        "the result value of longest with and announcement: {}",
        result
    );
}

// the lifetime of the return reference is at least the smaller lifetime between x's or y's
// annotation lifetimes does not change the actual lifetime
// it just allows the compiler to check if you actual lifetime conforms to what you define in the function declaration
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

// even though y has not lifetime this is fine since the return object has ntg to do with y
// in this code
fn longest_v2<'a>(x: &'a str, y: &str) -> &'a str {
    x
}

// even though the function declarations says that the return refernce has the same lifetime as x
// but for this code the actual return object is not related to the lifetime of x
// hence can't compile
// since lieftime parameters don't change lifetimes, the best fix is to return an owned type
// fn longest_v3<'a>(x: &'a str, y: &str) -> &'a str {
//     let result = String::from("really long string");
//     result.as_str()
// }

// compiler will infer you are trying to do this
// since you are returning slice of the input parameter
// fn first_word<'a>(s: &'a str) -> &'a str {}
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

// lifetime elision
// The first rule is that the compiler assigns a lifetime parameter to each parameter that’s a reference.
// In other words, a function with one parameter gets one lifetime parameter: fn foo<'a>(x: &'a i32);
// a function with two parameters gets two separate lifetime parameters: fn foo<'a, 'b>(x: &'a i32, y: &'b i32); and so on.

//The second rule is that, if there is exactly one input lifetime parameter,
// that lifetime is assigned to all output lifetime parameters: fn foo<'a>(x: &'a i32) -> &'a i32.

// The third rule is that, if there are multiple input lifetime parameters,
// but one of them is &self or &mut self because this is a method,
// the lifetime of self is assigned to all output lifetime parameters.
// This third rule makes methods much nicer to read and write because fewer symbols are necessary.

fn longest_with_an_announcement<'a, T>(x: &'a str, y: &'a str, ann: T) -> &'a str
where
    T: Display,
{
    println!("Announcement! {ann}");
    if x.len() > y.len() { x } else { y }
}
