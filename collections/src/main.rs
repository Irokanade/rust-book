use std::collections::HashMap;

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

struct DepartmentEmployees {
    department_employees: hashbrown::HashMap<String, Vec<String>>,
}

impl DepartmentEmployees {
    fn new() -> Self {
        Self {
            department_employees: hashbrown::HashMap::new(),
        }
    }

    fn add_department_employee_v1(self: &mut Self, department: &str, employee: &str) {
        match self.department_employees.get_mut(department) {
            Some(employees) => employees.push(employee.to_owned()),
            None => {
                self.department_employees
                    .insert(department.to_owned(), vec![employee.to_owned()]);
            }
        }
    }

    fn add_department_employee_v2(self: &mut Self, department: &str, employee: &str) {
        // by using hashbrown entry_ref we can save on one more lookup
        // but this is not in the std HashMap :'(
        self.department_employees
            .entry_ref(department)
            .or_default()
            .push(employee.to_owned());
    }

    fn list_employees_by_department(self: &Self, department: &str) {
        let employees = self.department_employees.get(department);
        match employees {
            Some(employees) => {
                for employee in employees {
                    println!("{employee}");
                }
            }
            None => println!("Department '{department}' not found"),
        }
    }
}

fn main() {
    // macro to create a new vector that holds the values you give it
    let mut v = vec![1, 2, 3, 4, 5];

    let mut v1 = Vec::new();
    v1.push(5);
    v1.push(6);
    v1.push(7);
    v1.push(8);
    v1.push(8);
    v1.push(8);
    v1.push(1);
    v1.push(2);
    v1.push(2);

    println!("median of v1 is: {}", median(&mut v1));
    println!("mode of v1 is: {}", mode(&v1));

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
    let s = String::new();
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

    // o.o it infers the k v type based on my first insert
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    let team_name = String::from("Blue");
    // get returns Option<&V>
    // copied() returns Option<V> by calling option instead of &V
    // unwrap_or() to get score or default to 0
    let score = scores.get(&team_name).copied().unwrap_or(0);
    println!("{team_name} score is: {score}");

    // iterating over HashMap
    for (key, value) in &scores {
        println!("{key}, {value}");
    }

    let field_name = String::from("Favourite colour");
    let field_value = String::from("Blue");

    let mut map = HashMap::new();
    // inserts moves k v into the HashMap
    map.insert(field_name, field_value);
    // println!("is field_name still valid: {}", field_name);
    // println!("is field_value still valid: {}", field_value);

    // overwriting a value
    scores.insert(String::from("Blue"), 25);
    println!("{scores:?}");

    // adding key and value only if said key is not present
    // does not do anything since key Blue exist
    // entry() returns Entry enum
    let old_value = scores.entry(String::from("Blue")).or_insert(50);
    println!(
        "entry() returns mutable reference to the current/new value: {}",
        old_value
    );
    // inserts as Red key does not exist
    let new_value = scores.entry(String::from("Red")).or_insert(50);
    println!(
        "entry() returns mutable reference to the current/new value: {}",
        new_value
    );
    println!("{scores:?}");

    // updating a value based on the old value
    let text = "hello world wonderful world";
    let mut map = HashMap::new();
    for word in text.split_whitespace() {
        // we can do it in one line but im curious to what Entry is
        // let count = map.entry(word).or_insert(0);
        let count_entry = map.entry(word);
        let count = count_entry.or_insert(0);
        *count += 1;
    }
    println!("{map:?}");

    let mut reverse_me = String::from("rust");
    reverse_ascii_string(&mut reverse_me);
    println!("reverse_me(rust): {}", reverse_me);

    let mut pig_latinze_1 = String::from("first");
    let mut pig_latinze_2 = String::from("apple");
    to_pig_latin(&mut pig_latinze_1);
    to_pig_latin(&mut pig_latinze_2);
    println!("to pig latin: {}", pig_latinze_1);
    println!("to pig latin: {}", pig_latinze_2);

    let mut department_employees = DepartmentEmployees::new();

    department_employees.add_department_employee_v1("Engineering", "Michael");
    department_employees.add_department_employee_v1("Marketing", "Bob");
    department_employees.add_department_employee_v2("Engineering", "Alice");

    department_employees.list_employees_by_department("Engineering");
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

fn median(v: &mut [i32]) -> i32 {
    assert!(!v.is_empty(), "cannot compute median of an empty slice");
    v.sort_unstable();
    v[v.len() / 2]
}

fn mode(v: &[i32]) -> i32 {
    assert!(!v.is_empty(), "cannot compute mode of an empty slice");
    let mut freqs: HashMap<i32, u32> = HashMap::new();
    for &num in v {
        let count = freqs.entry(num).or_insert(0);
        *count += 1;
    }

    let mut best_num = v[0];
    let mut best_count = 0;

    for (&num, &count) in &freqs {
        if count > best_count {
            best_count = count;
            best_num = num;
        }
    }
    best_num
}

fn to_pig_latin(s: &mut String) {
    let first_char = s.chars().next().unwrap();

    // if first char is vowel append -hey
    const VOWELS: &str = "AEIOUaeiou";
    for c in VOWELS.chars() {
        if first_char == c {
            // preallocate 4 extra chars for "-hey" or "-ay"
            s.reserve(4);
            s.push_str("-hey");
            return;
        }
    }

    // else find first consonant and move it to the end and append ay
    // but since the first char is not vowel then our first char is a consonant lol
    // since we are going to reserve 3 extra this might copy
    // if we call remove after reserve, remove will shift causing another copy
    // hence creating new string copy once then move into result saves one copy

    let (second_char_idx, _) = s.char_indices().nth(1).unwrap();
    let mut new_string = String::with_capacity(s.len() + 3);
    new_string.push_str(&s[second_char_idx..]);
    new_string.push('-');
    new_string.push(first_char);
    new_string.push_str("ay");

    // cheap swap strings via move
    *s = new_string;
}
