#[test]
fn iterator_demonstration() {
    let v1 = vec![1, 2, 3];

    let mut v1_iter = v1.iter();

    assert_eq!(v1_iter.next(), Some(&1));
    assert_eq!(v1_iter.next(), Some(&2));
    assert_eq!(v1_iter.next(), Some(&3));
    assert_eq!(v1_iter.next(), None);
}

#[test]
fn iterator_sum() {
    let v1 = vec![1, 2, 3];

    let v1_iter = v1.iter();

    // methods that call next are called consuming adapters
    // because clling them uses up the iterator
    // v1 iter moves into sum method
    let total: i32 = v1_iter.sum();

    // won't compile since v1_iter is moved into sum method
    // let invalid_state = v1_iter.next();

    assert_eq!(total, 6);
}
