pub struct Person {
    pub name: String,
    pub age: u8
}
// Finish the function
pub fn is_adult(person: &Person) -> bool {
    person.age >= 18 
} 

fn main() {
    let person = Person{name: "filipe".to_string(),age:17};
    println!("{} {}",person.name,person.age);
    println!("is filipe an adult? {}",is_adult(&person));
}