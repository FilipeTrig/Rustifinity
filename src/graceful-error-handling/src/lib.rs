pub fn parse_percentage(input: &str) -> Result<u8, String> {
    match input.parse() {
        Ok(x) => if x<0 || x>100 {
                    return Err ("Percentage out of range".to_string())
                }else {
                    return Ok(x)
                },
        Err(_)=>return Err("Invalid input".to_string())
    }
    /*
    match input.parse::<u8>() {
        Ok(n) if (0..=100).contains(&n) => Ok(n),
        Ok(_) => Err("Percentage out of range".to_string()),
        Err(_) => Err("Invalid input".to_string()),
    }
    */
}

// Example usage
pub fn main() {
    let result = parse_percentage("50");
    assert_eq!(result, Ok(50));

    let result = parse_percentage("101");
    assert_eq!(result, Err("Percentage out of range".to_string()));

    let result = parse_percentage("abc");
    assert_eq!(result, Err("Invalid input".to_string()));
}
