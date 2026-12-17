fn main() {
    let v1 = vec![1, 2, 3];
    // rust iterators are lazy, they have no effect until you call methods
    // that consume the iterator to use it up
    let v1_iter = v1.iter();

    // for loop under the hood implicitly created and consumed an interator
    for val in v1_iter {
        println!("Got: {val}");
    }
}
