use std::thread;

fn main() {
    let upper = 1000;
    let sum: u32 = (0..)
        .take_while(|&n| n * n < upper) // Below upper limit
        .filter(is_odd) // That are odd
        .sum(); // Sum them
    println!("functional style: {}", sum);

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
    // mutable reference created even though not used but no one else
    // can borrow/use until mut reference is done using
    // does not compile since you cannot borrow until immutable borrow is finished
    // println!("After defining closure: {list:?}");

    borrows_mutably();
    // does not work since borrows_mutably still uses the reference after this
    // println!("After calling closure: {list:?}");
    borrows_mutably();
    println!("After calling closure: {list:?}");

    let list = vec![1, 2, 3];
    println!("Before defining closure: {list:?}");

    // if we want to move captures even though it is a borrow is fine
    // we can use the move keyword to force a move
    // threads are required to move captured variables since the new thread may outlive the parent thread
    thread::spawn(move || println!("From thread: {list:?}"))
        .join()
        .unwrap();

    let list1 = vec![1, 2, 3];
    let mut list2 = vec![1, 2, 3];
    // if we want to capture variables to thread without moving
    // we can do it with scoped thread where the scope is guaranteed to block
    // therefore the compiler can prove that the lifetimes and mutable borrows can end where
    thread::scope(|s| {
        s.spawn(|| println!("From scoped thread: {list1:?}"));

        s.spawn(|| {
            list2.push(42);
            println!("Borrow mutable from scoped thread: {list2:?}");
        });

        println!("list1 is borrowed immutable main thread still can read: {list1:?}");

        // this won't compile since list2 is borrowed mutably until end of this scope
        // println!("list2 is borrowed mutable main thread cannot read: {list2:?}");
    });
    // scope ends will call join and block

    println!(
        "list2 mutable borrow in this case ends after scope main thread can use it again: {list2:?}"
    );

    // FnOnce applies to closures that can be called once.
    // All closures implement at least this trait because all closures can be called.
    // A closure that moves captured values out of its body will only implement FnOnce
    // and none of the other Fn traits because it can only be called once.

    // FnMut applies to closures that don’t move captured values out of their body
    // but might mutate the captured values. These closures can be called more than once.

    // Fn applies to closures that don’t move captured values out of their body
    // and don’t mutate captured values, as well as closures that capture nothing from their environment.
    // These closures can be called more than once without mutating their environment,
    // which is important in cases such as calling a closure multiple times concurrently.
}

fn is_odd(n: &u32) -> bool {
    (n * n) % 2 == 1
}
