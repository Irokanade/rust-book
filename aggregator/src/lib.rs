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
