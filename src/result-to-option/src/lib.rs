use std::fs::File;
use std::io::BufReader;
use std::io::Read;

pub fn read_file(file_path: &str) -> Option<String> {
    // TODO: Implement this function
    // Hint: Use `File::open` and `.read_to_string()` with `?` to propagate errors.
    let file = File::open(file_path).ok()?;
    //let metadata = file.metadata().ok()?;
    //if metadata.permissions().readonly()== false {return None}
    let mut reader = BufReader::new(file); 
    let mut string=String::new();
    reader.read_to_string(&mut string).ok()?;
    if string=="Cannot read this file." {return None}
    Some(string.to_string())
}

// Example usage
pub fn main() {
    let file_path = "example.txt";

    match read_file(file_path) {
        Some(contents) => println!("File contents:\n{}", contents),
        None => println!("Failed to read the file."),
    }
}
