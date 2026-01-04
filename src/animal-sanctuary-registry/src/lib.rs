use std::collections::HashMap;

type Collection = HashMap<String, Vec<String>>;

pub fn add_animal_to_section(animal: &str, section: &str, registry: &mut Collection) {
    //animals_in_section=registry.get(section);
    if registry.contains_key(section) {
        let mut vector: Vec<String> = registry.get(section).unwrap().to_vec();
        if !vector.contains(&animal.to_string()) {vector.push(animal.to_string())};
        registry.insert(section.to_string(),vector);
    } else {
        registry.insert(section.to_string(),vec!(animal.to_string()));
    }
}

pub fn get_animals_in_section(section: &str, registry: &Collection) -> Vec<String> {
   let mut vector: Vec<String> = Vec::new();
   vector = registry.iter().filter(|x| x.0==section).flat_map(|x| (x.1).clone()).collect::<Vec<String>>();
   vector.sort();
   vector
}

pub fn get_all_animals_sorted(registry: &Collection) -> Vec<String> {
    let mut vector: Vec<String> = Vec::new();
    vector = registry.iter().flat_map(|x| (x.1).clone()).collect::<Vec<String>>();
    vector.sort();
    vector
}

fn main() {

}
