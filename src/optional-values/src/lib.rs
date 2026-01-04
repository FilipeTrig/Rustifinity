pub fn find_first_even(numbers: &[i32]) -> Option<i32> {
    //if let Some(number) = numbers.iter().filter(|x| *x%2==0).collect::<Vec<_>>().first() {
    //    Some(**number)
    //} else {
    //    None
    //}
    if let res = numbers.iter().find(|x| *x%2==0).copied() {
        res
    } else {
        None
    }
}
// Example usage
pub fn main() {
    let nums1 = vec![1, 3, 5, 8];
    let nums2 = vec![1, 3, 5];

    println!("{:?}", find_first_even(&nums1)); // Output: Some(8)
    println!("{:?}", find_first_even(&nums2)); // Output: None
}
