struct Point<T> {
    x: T,
    y: T,
}

struct PointV2<T, U> {
    x: T,
    y: U,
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

    let _integer = Point { x: 5, y: 10 };
    let _float = Point { x: 1.0, y: 4.0 };

    // wont compile since the two types must be the same based on our definition
    // let wont_work = Point { x: 5, y: 4.0 };

    let _both_integer = PointV2 { x: 5, y: 10 };
    let _both_float = PointV2 { x: 1.0, y: 4.0 };
    // since now V2 accepts 2 types we can do this now
    let _integer_and_float = PointV2 { x: 5, y: 4.0 };
}
