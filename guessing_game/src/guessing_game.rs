pub struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Guess {
        if value < 1 {
            panic!("Guess value must be greater than or equal to 1, got {value}");
        } else if value > 100 {
            panic!("Guess value must be less than or equal to 100, got {value}");
        }

        Guess { value }
    }

    // because value is private as impl getter
    // value is private so that value will not be set outside of the new()
    pub fn value(&self) -> i32 {
        self.value
    }
}
