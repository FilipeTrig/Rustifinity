use std::fs::File;
use std::io::BufRead;
use std::io::BufReader;
use std::io;

pub fn sum_integers_from_file(file_path: &str) -> Result<i32, io::Error> {
    // TODO: Implement this function
    // Hint: Use `File::open`, `BufReader::new`, and `.lines()` to process the file.
    // Use `?` to propagate errors and `io::Error::new` for custom errors.
    let mut f= File::open(file_path)?;
    let mut reader = BufReader::new(f);
    let mut buffer = String::new();
    let mut sum =0;
    /* 
    loop  {
        reader.read_line(&mut buffer)?;
        match buffer.parse::<i32>() {
            Ok(_) if buffer.len()==0 => return Ok(sum),
            Ok(x) => sum+=x,             
            Err(e) => return e.map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid number"))?
        } 
    }
    */
    // while reader.read_line(&mut buffer)? >0 {
    //     let num = buffer?.parse::<i32>().map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid number"))?; 
    //     //match num {
    //     sum+=num;             
    // }
    // Ok(sum)
    for line in reader.lines() {
        let num = line?.parse::<i32>().map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "Invalid number"))?;
        sum+=num
    }
    Ok(sum)
    //OK(())
    /*
    match f {
        Ok(()) => OK(()),
        Err(_) => std::io::Error::new(io::ErrorKind::InvalidFilename, "can't open file")
    }
    */
}

// Example usage
pub fn main() {
    let file_path = "numbers.txt";

    match sum_integers_from_file(file_path) {
        Ok(sum) => println!("The sum is: {}", sum),
        Err(e) => eprintln!("Error: {}", e),
    }
}
