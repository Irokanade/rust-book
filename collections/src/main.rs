enum SpreadsheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}

fn main() {
    // macro to create a new vector that holds the values you give it
    let mut v = vec![1, 2, 3, 4, 5];

    let mut v1 = Vec::new();
    v1.push(5);
    v1.push(6);
    v1.push(7);
    v1.push(8);

    let third: &i32 = &v[2];
    println!("The third element is {third}");

    let third: Option<&i32> = v.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is not third element"),
    }

    // program will panic
    // let does_not_exist = &v2[100];

    // here it is optional type can be none
    let _does_not_exist = v.get(100);

    let first = &v[0];
    // pushing elements to vector may resize and will invalidate references
    // hence this will not compile since we try to use invalid reference
    // v.push(6);

    println!("The first element is: {first}");

    // iterating over shared references
    for i in &v {
        println!("{i}");
    }

    // iterating over mutable references
    for i in &mut v {
        *i += 50;
    }

    // storing enums in Vec
    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];

    // droping Vec drops its elements too
    {
        let v = vec![1, 2, 3, 4];
        // do stuff with v
    } // <- v goes out of scope and is freed here
}
