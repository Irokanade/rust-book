pub mod guessing_game;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "less than or equal to 100")]
    fn greater_than_100() {
        // expected compares if substring of this is in the panic
        guessing_game::Guess::new(200);
    }
}
