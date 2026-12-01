use rand::{RngExt, prelude::*};
use std::collections::HashMap;

fn main() {
    // structs on the other hand is idiomatic to import all the way
    // unlike in functions where we do until like collections in this case
    let mut map = HashMap::new();
    map.insert(1, 2);

    let secret_number = rand::rng().random_range(1..=100);
}
