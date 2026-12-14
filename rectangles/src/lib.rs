#[derive(Debug)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    // any function declared here are called associated functions

    pub fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }

    // functions that take self are called methods
    pub fn area(self: &Self) -> u32 {
        self.width * self.height
    }

    pub fn width(&self) -> bool {
        self.width > 0
    }

    pub fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    pub fn set_height(self: &mut Self, height: u32) {
        self.height = height;
    }

    pub fn steal(self: Self) {
        println!("i've stolen self and self is now invalid state after calling this function");
    }
}

#[cfg(test)]
mod tests {
    // Because the tests module is an inner module,
    // we need to bring the code under test in the outer module into the scope of the inner module.
    // We use a glob here, so anything we define in the outer module is available to this tests module
    use super::*;

    #[test]
    fn larger_can_hold_smaller() {
        let larger = Rectangle {
            width: 8,
            height: 7,
        };
        let smaller = Rectangle {
            width: 5,
            height: 1,
        };
        assert!(larger.can_hold(&smaller));
    }

    #[test]
    fn smaller_cannot_hold_larger() {
        let larger = Rectangle {
            width: 8,
            height: 7,
        };
        let smaller = Rectangle {
            width: 5,
            height: 1,
        };

        assert!(!smaller.can_hold(&larger));
    }
}
