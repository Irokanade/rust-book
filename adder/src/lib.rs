pub fn add(left: u64, right: u64) -> u64 {
    internal_adder(left, right)
}

pub fn add_two(a: u64) -> u64 {
    a + 2
}

fn internal_adder(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exploration() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }

    // #[test]
    // fn another() {
    //     panic!("Make this test fail");
    // }

    #[test]
    fn it_adds_two() {
        let result = add_two(2);
        assert_eq!(result, 4);
    }

    #[test]
    fn it_works() -> Result<(), String> {
        // test function that returns Result can now use the ? operator
        // we also can't use the #[should_panic] annotation on test that use Result<T, E>
        let result = add(2, 2);

        if result == 4 {
            Ok(())
        } else {
            Err(String::from("two plus two does not equal four"))
        }
    }

    #[test]
    fn add_two_and_two() {
        let result = add_two(2);
        assert_eq!(result, 4);
    }

    #[test]
    fn add_three_and_two() {
        let result = add_two(3);
        assert_eq!(result, 5);
    }

    #[test]
    fn one_hundred() {
        let result = add_two(100);
        assert_eq!(result, 102);
    }

    #[test]
    #[ignore]
    fn expensive_test() {
        println!("code that takes an hour to run");
    }

    #[test]
    fn internal() {
        // rust allows us to use private functions in tests
        let result = internal_adder(2, 2);
        assert_eq!(result, 4);
    }
}
