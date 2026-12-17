use std::io::{Error, ErrorKind};

struct Point<T> {
    x: T,
    y: T,
}

impl<T> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// only type f32 has this method
// pretty cool
impl Point<f32> {
    fn distance_from_origin(&self) -> f32 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

struct PointV2<X1, Y1> {
    x: X1,
    y: Y1,
}

impl<X1, Y1> PointV2<X1, Y1> {
    fn mixup<X2, Y2>(self, other: PointV2<X2, Y2>) -> PointV2<X1, Y2> {
        PointV2 {
            x: self.x,
            y: other.y,
        }
    }
}

// generics in enums
enum MyOption<T> {
    Some(T),
    None,
}

impl<T> MyOption<T> {
    // FnOnce trait means unwrap_or_else will not call f more than once
    // Because all closures implement FnOnce,
    // unwrap_or_else accepts all three kinds of closures and is as flexible as it can be.
    fn unwrap_or_else<F>(self, f: F) -> T
    where
        F: FnOnce() -> T,
    {
        match self {
            MyOption::Some(x) => x,
            MyOption::None => f(),
        }
    }
}

enum MyResult<T, E> {
    Ok(T),
    Err(E),
}

impl<T, E> MyResult<T, E> {
    pub fn unwrap(self) -> T {
        match self {
            MyResult::Ok(value) => value,
            MyResult::Err(_) => panic!("called `MyResult::unwrap()` on an Err value"),
        }
    }
}

fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];

    for item in list {
        if item > largest {
            largest = item;
        }
    }

    largest
}

fn main() {
    let number_list = vec![34, 50, 25, 100, 65];

    let result = largest(&number_list);
    println!("The largest number is {result}");

    let number_list = vec![102, 34, 6000, 89, 54, 2, 43, 8];

    let result = largest(&number_list);
    println!("The largest number is {result}");

    let char_list = vec!['y', 'm', 'a', 'q'];

    let result = largest(&char_list);
    println!("The largest char is {result}");

    let integer = Point { x: 5, y: 10 };
    let _float = Point { x: 1.0, y: 4.0 };
    let single = Point {
        x: 1.0f32,
        y: 4.0f32,
    };

    println!("integer.x: {}", integer.x());
    println!(
        "distance of float var to origin: {}",
        single.distance_from_origin()
    );

    // wont compile since the two types must be the same based on our definition
    // let wont_work = Point { x: 5, y: 4.0 };

    let _both_integer = PointV2 { x: 5, y: 10 };
    let _both_float = PointV2 { x: 1.0, y: 4.0 };
    // since now V2 accepts 2 types we can do this now
    let _integer_and_float = PointV2 { x: 5, y: 4.0 };

    let p1 = PointV2 { x: 5, y: 10.4 };
    let p2 = PointV2 { x: "Hello", y: 'c' };

    let p3 = p1.mixup(p2);
    println!("p3 = {{ x: {}, y: {} }}", p3.x, p3.y);

    let my_option_some = MyOption::Some(5);
    let my_option_none: MyOption<i32> = MyOption::None;
    match my_option_none {
        MyOption::Some(value) => println!("Value is {value}"),
        MyOption::None => println!("Value is None"),
    }

    if let MyOption::Some(value) = my_option_some {
        println!("Value is {value}");
    } else {
        println!("Value is none :(");
    }

    let my_some = my_option_some.unwrap_or_else(|| {
        println!("Value is None, calling fallback to return 0");
        0
    });
    println!("my_some: {my_some}");

    let maybe_result: MyResult<i32, std::io::Error> = MyResult::Ok(200);
    let result = maybe_result.unwrap(); // custom unwrap()
    println!("result is: {result}");

    let maybe_result: MyResult<i32, std::io::Error> =
        MyResult::Err(Error::new(ErrorKind::Other, "error message"));
    if let MyResult::Err(e) = maybe_result {
        println!("{}", e);
    }
}
