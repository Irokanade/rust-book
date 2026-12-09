use std::fmt::{Debug, Display};

pub trait Summary {
    // traits are similar to interfaces in other languages, although with some differences
    // compiler will enforce the Summary trait type must have this function signatore
    fn summarize_author(&self) -> String;

    fn summarize(&self) -> String {
        // or we can also give summarize default behavior
        // default implementationscan call other methods in the same trait
        format!("(Read more from {}...)", self.summarize_author())
    }
}

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize_author(&self) -> String {
        format!("@{}", self.author)
    }

    fn summarize(&self) -> String {
        // note that it isn’t possible to call the default implementation
        // from an overriding implementation of that same method
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

pub struct SocialPost {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub repost: bool,
}

impl Summary for SocialPost {
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }

    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

pub struct DefaultArticle {
    pub title: String,
    pub content: String,
}

impl Summary for DefaultArticle {
    fn summarize_author(&self) -> String {
        format!("@anonymous")
    }
}

pub fn notify_syntax_sugar(item: &impl Summary) {
    // this parameter accepts any type that implements the Summary trait
    println!("Breaking news! {}", item.summarize());
}

pub fn notify<T: Summary>(item: &T) {
    // this the verbose version
    println!("Breaking news! {}", item.summarize());
}

pub fn notify_two<T: Summary>(item1: &T, item2: &T) {
    // with generics we force both parameters to be the same type
    println!(
        "2 new articles: {} ,{}",
        item1.summarize(),
        item2.summarize()
    )
}

pub fn notify_with_display_v1(item: &(impl Summary + Display)) {
    // multiple trait bounds with + syntax
    println!("{item} summary: {}", item.summarize());
}

pub fn notify_with_display_v2<T: Summary + Display>(item: &T) {
    // multiple trait bounds with + syntax
    println!("{item} summary: {}", item.summarize());
}

// too many trait bounds can be hard to read
// fn some_function<T: Display + Clone, U: Clone + Debug>(t: &T, u: &U) -> i32 {
pub fn some_function<T, U>(t: &T, u: &U) -> i32
where
    T: Display + Clone,
    U: Clone + Debug,
{
    println!("{t} {u:?}");
    1
}

pub fn returns_summarizable() -> impl Summary {
    // return type implements Summary trait
    SocialPost {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        repost: false,
    }
}

// this won't compile as you can only use impl trait for single return type
// in this case we might return 2 different types
// fn returns_summarizable_wont_compile(switch: bool) -> impl Summary {
//     if switch {
//         NewsArticle {
//             headline: String::from("Penguins win the Stanley Cup Championship!"),
//             location: String::from("Pittsburgh, PA, USA"),
//             author: String::from("Iceburgh"),
//             content: String::from(
//                 "The Pittsburgh Penguins once again are the best \
//                  hockey team in the NHL.",
//             ),
//         }
//     } else {
//         SocialPost {
//             username: String::from("horse_ebooks"),
//             content: String::from("of course, as you probably already know, people"),
//             reply: false,
//             repost: false,
//         }
//     }
// }

pub struct Pair<T> {
    pub x: T,
    pub y: T,
}

impl<T> Pair<T> {
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Display + PartialOrd> Pair<T> {
    // implements if its inner type implements PartialOrd trait and Diplay trait
    pub fn cmp_display(&self) {
        if self.x >= self.y {
            println!("The largest member is x = {}", self.x);
        } else {
            println!("The largest number is x = {}", self.y);
        }
    }
}

impl<T: Display> Summary for T {
    fn summarize_author(&self) -> String {
        format!("summarize_author: {}", self.to_string())
    }
}
