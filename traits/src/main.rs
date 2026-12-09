use aggregator::{DefaultArticle, NewsArticle, SocialPost, Summary, notify};

fn main() {
    let post = SocialPost {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        repost: false,
    };

    println!("1 new post: {}", post.summarize());

    let article = NewsArticle {
        headline: String::from("im learning rust"),
        author: String::from("irokanade"),
        location: String::from("code editor is my home <3"),
        content: String::from("I am happy to announce that I am currently learning Rust"),
    };

    println!("1 new article: {}", article.summarize());

    let article = NewsArticle {
        headline: String::from("Penguins win the Stanley Cup Championship!"),
        location: String::from("Pittsburgh, PA, USA"),
        author: String::from("Icebrugh"),
        content: String::from(
            "The Pittsburgh Penguins once again are the best \
            hockey team in the NHL.",
        ),
    };

    println!("New article available! {}", article.summarize());

    let default_article = DefaultArticle {
        title: String::from("placeholder title"),
        content: String::from("placeholder content"),
    };

    println!("New article available! {}", default_article.summarize());

    notify(&default_article);

    let hello_kitty = String::from("hello kitty");
    // wow i can do stuff like this
    // since String impl Display
    // and impl<T: Display> Summary for T {}
    // hence any Display trait wil also impl Summary trait
    // thanks to blanket implementations
    let hello_kitty_author_summary = hello_kitty.summarize_author();
    println!("{hello_kitty_author_summary}");
}
