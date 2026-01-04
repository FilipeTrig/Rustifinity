pub fn transform_even_odd(slice: &mut [i32]) {
    // Your code here: iterate over the mutable slice and modify its elements.
    slice.iter_mut().for_each(|x|  *x = match *x%2==0{
        true => *x*2,
        false => *x-1
    });
}

fn main() {
    let mut numbers = [1, 2, 3, 4, 5, 6];
    transform_even_odd(&mut numbers);
    numbers.iter().for_each(|x| println!("{}", x));
    //println!("{}",numbers)
}