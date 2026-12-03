enum SpreadsheetCell {
    Int(i32),
    Float(f64),
    Text(String),
}

// Conceptual representation of `&[u8]` (wide / fat pointer)
struct SliceRefU8<'a> {
    ptr: *const u8, // 8 bytes on 64-bit: address of first byte
    len: usize,     // 8 bytes on 64-bit: number of bytes in slice
    _marker: core::marker::PhantomData<&'a [u8]>,
}

// Conceptual representation of `&[u8; 4]` (thin pointer)
struct ArrayRefU8_4<'a> {
    ptr: *const [u8; 4], // 8 bytes on 64-bit: just the address
    _marker: core::marker::PhantomData<&'a [u8; 4]>,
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
    let _row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];

    // droping Vec drops its elements too
    {
        let _v = vec![1, 2, 3, 4];
        // do stuff with v
    } // <- v goes out of scope and is freed here

    let bytes = b"rust";
    let s_bytes = "rust".as_bytes();

    // thin pointer the "size 4" is inline into code hence dont need to store size in memory
    // the size must also be known at compiletime
    assert_eq!(size_of::<&[u8; 4]>(), size_of::<usize>());
    // fat pointer stores the size in memory together with the pointer
    assert_eq!(size_of::<&[u8]>(), 2 * size_of::<usize>());

    assert_eq!(bytes, s_bytes);

    // create a new empty String
    let mut s = String::new();
    println!("emtpy String {}", s);

    // create with initial content
    let data = "initial contents";
    let s = data.to_string();
    println!("String created with to_string() {}", s);

    // or just do it inline
    let s = "initial contents".to_string();
    println!("String created with to_string() {}", s);

    // prefer to use the method since it uses to_owned under the hood
    // which turns borrowed data into owned data
    let s = String::from("inittial contents");
    println!("String created with from(s: &str): {s}");

    // appending with push_str
    let mut s1 = String::from("foo");
    let s2 = "bar";
    s1.push_str(s2);
    println!("String appended with push_str {}", s1);
    // push_str takes a slice thus we can continue using s2
    println!("s2 is still valid state: {s2}");

    // push chars to String
    let mut s = String::from("lo");
    s.push('l');
    println!("push(ch: char) {}", s);

    let s1 = String::from("Hello, ");
    let s2 = String::from("world!");
    // the + operator function signature looks something like
    // fn add(self, s: &str) -> String {
    // the compiler can coerce the &String argument into a &str
    let s3 = s1 + &s2; // s1 has been moved here and is invalid after this
    println!("s3 concated with +: {}", s3);

    let mut s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");
    let s = s1 + "-" + &s2 + "-" + &s3;
    println!("{}", s);

    // macro for combining complicated strings
    s1 = String::from("tic"); // reassign to new string since s1 is moved
    // format! only uses references
    let s = format!("{s1}-{s2}-{s3}");
    println!("{}", s);

    // rust does not support indexing into strings
    // since String is a wrapper to Vec<u8> but Strings support UTF-8
    // some characters are 2 bytes long hence indexing into u8 might give
    // uninteded behaviours
    // let s1 = String::from("hi");
    // let h = s1[0];

    // Rather than indexing using [] with a single number,
    // you can use [] with a range to create a string slice containing particular bytes
    let hello = "Здравствуйте";
    println!("utf-8 str: {hello}");
    // also this slice would have like bounds checking for utf-8
    let hello_slice = &hello[0..4];
    println!("slice into &str is fine but not index: {}", hello_slice);

    // iterating over strings
    // chars
    for c in "Зд".chars() {
        println!("{c}");
    }

    // bytes
    for b in "Зд".bytes() {
        println!("{b}");
    }
}

fn reverse_ascii_string(s: &mut String) {
    unsafe {
        let bytes_slice = s.as_bytes_mut();
        let mut left = 0;
        let mut right = 1;

        while left < right {
            let temp = bytes_slice[left];
            bytes_slice[left] = bytes_slice[right];
            bytes_slice[right] = temp;

            left += 1;
            right -= 1;
        }
    }
}
