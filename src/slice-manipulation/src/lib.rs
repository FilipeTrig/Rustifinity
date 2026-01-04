pub fn update_slice(slice: &mut [i32], indices: &[usize], value: i32) {
    // Implement your logic here
    /*
    for indice in indices {
        if slice.into_iter().nth(*indice).is_some() {
           *slice.into_iter().nth(*indice).unwrap() = value;            
        };
    } 
    */
    for &index in indices { 
        if let Some(elem) = slice.get_mut(index) {
            *elem = value;
        } 
    }      
}
