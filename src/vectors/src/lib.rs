pub fn add_elements(vec: &mut Vec<i32>, elements: &[i32]) {
    elements.iter().for_each(|x| vec.push(*x))
}

pub fn remove_element(vec: &mut Vec<i32>, index: usize) {
    if vec.len()>0 && vec.len()>index {
        vec.remove(index);
    }
}

pub fn get_element(vec: &Vec<i32>, index: usize) -> Option<i32> {
    /*if vec.len()==0 || vec.len()<=index {
        None
    } else {    
        if let result = Some(vec[index]) {
            Some(vec[index])
        } else {
            None
        }
    }
    */
    vec.get(index).copied()
}

// Example usage
pub fn main() {
    let mut vec = vec![1, 2, 3];
    add_elements(&mut vec, &[4, 5]);
    assert_eq!(vec, vec![1, 2, 3, 4, 5]);

    remove_element(&mut vec, 2);
    assert_eq!(vec, vec![1, 2, 4, 5]);

    assert_eq!(get_element(&vec, 1), Some(2));
    assert_eq!(get_element(&vec, 10), None);
}
