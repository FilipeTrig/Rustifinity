pub fn get_database_url() -> String {
    let my_string=std::env::var("DATABASE_URL").expect("DATABASE_URL environment variable is not set.");
    if !(my_string.starts_with("postgresql://")) {
        panic!("DATABASE_URL must start with 'postgresql://'")
    }
    my_string.to_string()
}

/// Example usage
pub fn main() {
    std::env::set_var("DATABASE_URL", "postgresql://localhost");

    let db_url = get_database_url();
    println!("Database URL: {}", db_url);

    std::env::remove_var("DATABASE_URL"); // Missing variable scenario
    get_database_url();

    std::env::set_var("DATABASE_URL", "mysql://localhost"); // Invalid prefix scenario
    get_database_url();
}
