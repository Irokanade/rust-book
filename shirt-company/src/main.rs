#[derive(Debug, PartialEq, Copy, Clone)]
enum ShirtColor {
    Red,
    Blue,
}

struct Inventory {
    shirts: Vec<ShirtColor>,
}

impl Inventory {
    fn giveaway(&self, user_preference: Option<ShirtColor>) -> ShirtColor {
        user_preference.unwrap_or_else(|| self.most_stocked())
    }

    fn most_stocked(&self) -> ShirtColor {
        let mut num_red = 0;
        let mut num_blue = 0;

        for color in &self.shirts {
            match color {
                ShirtColor::Red => num_red += 1,
                ShirtColor::Blue => num_blue += 1,
            }
        }

        if num_red > num_blue {
            ShirtColor::Red
        } else {
            ShirtColor::Blue
        }
    }
}

fn main() {
    let upper = 1000;
    let sum: u32 = (0..)
        .take_while(|&n| n * n < upper) // Below upper limit
        .filter(is_odd) // That are odd
        .sum(); // Sum them
    println!("functional style: {}", sum);

    let store = Inventory {
        shirts: vec![ShirtColor::Blue, ShirtColor::Red, ShirtColor::Blue],
    };

    let user_pref1 = Some(ShirtColor::Red);
    let giveaway1 = store.giveaway(user_pref1);
    println!(
        "The user with preference {:?} gets {:?}",
        user_pref1, giveaway1
    );

    let user_pref2 = None;
    let giveaway2 = store.giveaway(user_pref2);
    println!(
        "The user with prefence {:?} get {:?}",
        user_pref2, giveaway2
    );

    // where my closure is called on more than one type the compiler cannot infer which type
    let example_closure = |x| x;

    // therefore if we want the compiler infer we can only call with one type
    let s = example_closure(String::from("hello"));
    // let n = example_closure(5);
    println!("{s}");

    // capturing references or moving ownership
    let list = vec![1, 2, 3];
    println!("Before defining closure: {list:?}");

    let only_borrows = || println!("From closure: {list:?}");

    println!("Before calling closure: {list:?}");
    only_borrows();
    println!("After calling closure: {list:?}");

    let mut list = vec![1, 2, 3];
    println!("Before defining closure: {list:?}");

    let mut borrows_mutably = || list.push(7);

    borrows_mutably();
    // does not work since borrows_mutably still uses the reference after this
    // println!("After calling closure: {list:?}");
    borrows_mutably();
    println!("After calling closure: {list:?}");
}

fn is_odd(n: &u32) -> bool {
    (n * n) % 2 == 1
}
