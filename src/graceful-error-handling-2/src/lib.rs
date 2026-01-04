use std::error::Error;
// 1. Finish the definition
#[derive(Debug, PartialEq)]
pub enum ParsePercentageError {
    InvalidInput,
    OutOfRange,
}
impl std::fmt::Display for ParsePercentageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParsePercentageError::InvalidInput => write!(f, "invalid input"),
            ParsePercentageError::OutOfRange => write!(f, "value out of range (0-100)"),
        }
    }
}
impl Error for ParsePercentageError {}
// 2. Implement the `Error` trait
/*
pub fn parse_percentage(input: &str) -> Result<u8, ParsePercentageError> {
    // 3. Implement this function
    match input.parse::<u8>() {
        Ok(n) if n <= 100 => Ok(n),
        Ok(_) => Err(ParsePercentageError::OutOfRange),
        Err(_) => Err(ParsePercentageError::InvalidInput),
    }
}
*/    

pub fn parse_percentage(input: &str) -> Result<u8, ParsePercentageError> {
    match input.parse::<u8>() {
        Err(_) => Err(ParsePercentageError::InvalidInput),
        Ok(v) => {
            if v > 100 {
                Err(ParsePercentageError::OutOfRange) // Return Err
            } else {
                Ok(v) // Return Ok
            }
        }
    }
}
    

// Example usage
pub fn main() {
    let result = parse_percentage("50");
    println!("{:?}", result); // Should print: Ok(50)

    let result = parse_percentage("101");
    println!("{:?}", result); // Should print: Err(ParsePercentageError::OutOfRange)

    let result = parse_percentage("abc");
    println!("{:?}", result); // Should print: Err(ParsePercentageError::InvalidInput)
}
