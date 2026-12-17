use rectangles::Rectangle;

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    println!(
        "The area of the rectangle is {} square pixels",
        area(&rect1)
    );

    //  Putting the specifier :? inside the curly brackets
    // tells println! we want to use an output format called Debug
    println!("rect1 is {rect1:?}");

    if rect1.width() {
        println!("The rectangle has a nonzero width; it is {}", rect1.width);
    }

    // dbg! takes ownership
    // dbg! also prints to stderr
    let scale = 2;
    let mut rect2 = Rectangle {
        width: dbg!(30 * scale),
        height: 50,
    };

    rect2.set_height(55);

    // We don’t want dbg! to take ownership of rect1
    // so we use a reference to rect1 in the next call.
    dbg!(&rect2);

    println!("The area of the rect2 is {} square pixels", rect2.area());
    rect2.steal();
    // let area = rect2.area();

    // Here’s how it works: When you call a method with object.something(),
    // Rust automatically adds in &, &mut, or *
    // so that object matches the signature of the method.
    // In other words, the following are the same:
    // p1.distance(&p2);
    // (&p1).distance(&p2);

    let rect3 = Rectangle {
        width: 30,
        height: 50,
    };
    let rect4 = Rectangle {
        width: 10,
        height: 40,
    };
    let rect5 = Rectangle {
        width: 60,
        height: 45,
    };

    println!("Can rect3 hold rect4? {}", rect3.can_hold(&rect4));
    println!("Can rect3 hold rect5? {}", rect3.can_hold(&rect5));

    let _sq1 = Rectangle::square(30);

    let mut list = [
        Rectangle {
            width: 10,
            height: 1,
        },
        Rectangle {
            width: 3,
            height: 5,
        },
        Rectangle {
            width: 7,
            height: 12,
        },
    ];

    // The closure gets one argument in the form of a reference to
    // the current item in the slice being considered,
    // and it returns a value of type K that can be ordered.
    // sort_by_key is defined to take FnMut is that is calls
    // the closure multiple times: once for each item in the slice
    // our closure does not move capture out of the body so it meets the requirements
    list.sort_by_key(|r| r.width);
    list.sort_by_key(Rectangle::width); // alternate syntax
    println!("{list:#?}");

    // moving out of closure example, won't compile
    // let mut sort_operations = vec![];
    // let value = String::from("closure called");
    // the closure captures `value` and then moves `value` out of the environment by transferring
    // ownership of value to the sort_operations vector
    // since our closure will be called more than once moving would make the second call invalid
    // list.sort_by_key(|r| {
    //     sort_operations.push(value);
    //     r.width
    // });
    // println!("{list:#?}");

    // to mitigate the issue we keep a counter in the environment and just inc that
    // then the closure will just capture a mutable reference
    let mut list = [
        Rectangle {
            width: 10,
            height: 1,
        },
        Rectangle {
            width: 3,
            height: 5,
        },
        Rectangle {
            width: 7,
            height: 12,
        },
    ];

    let mut num_sort_operations = 0;
    list.sort_by_key(|r| {
        num_sort_operations += 1;
        r.width
    });
    println!("{list:#?}, sorted in {num_sort_operations} operations");
}

fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}
