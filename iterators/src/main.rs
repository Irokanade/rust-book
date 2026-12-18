fn main() {
    let v1 = vec![1, 2, 3];
    // rust iterators are lazy, they have no effect until you call methods
    // that consume the iterator to use it up
    let v1_iter = v1.iter();

    // for loop under the hood implicitly created and consumed an interator
    for val in v1_iter {
        println!("Got: {val}");
    }

    // iterator adpaters are methods on Iterator trait that don't consume the iterator
    // but instead produce different iterators by changing some aspect of the original iterator
    let v1 = vec![1, 2, 3];
    let result_it = v1.iter().map(|x| x + 1);

    // since iterators are lazy my iteartor is useless unless i do something with it
    // we now consume the iterator with collect
    let result: Vec<_> = result_it.collect();
    println!("result: {result:#?}");
}
