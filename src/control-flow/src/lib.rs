pub fn check_number_sign(number: i32) -> String {
    // Return `"positive"` if the number is positive.
    // Return `"negative"` if the number is negative.
    // Return `"zero"` if the number is zero.

    // Step 1:
    // Check if the number is positive.

    // Step 2:
    // Check if the number is negative.

    // Step 3:
    // Handle the case where it's neither positive nor negative.
    if !number.is_positive() && !number.is_negative() {
        return "zero".to_string()
    }
    match number.is_positive() {
        true => return "positive".to_string(),
        false=> return "negative".to_string(),
    }
}
