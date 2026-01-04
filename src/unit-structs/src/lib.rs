// Define a struct named `Logger`

pub struct Logger;
// Implement an associated function `log_message`
impl Logger {
    pub fn log_message(s: &str) {
        println!("[LOG]: {}", s);
    }
}
// That accepts a `&str` and prints the output.

// Example usage:
pub fn main() {
    Logger::log_message("Hello, World!");
}
