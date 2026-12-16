//! A template for Rust applications.
//!
//! See the [`maintenance_guide`] for how to set up a development environment.

#[cfg(doc)]
#[doc = include_str!("../docs/maintenance_guide.md")]
mod maintenance_guide {}

/// Returns the greeting that the application prints.
fn get_greeting() -> &'static str {
    "Hello, world!"
}

/// Prints the greeting.
fn main() {
    println!("{}", get_greeting());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The greeting has the expected text.
    #[test]
    fn greeting_is_hello_world() {
        assert_eq!(get_greeting(), "Hello, world!");
    }
}
