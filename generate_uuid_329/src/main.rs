use uuid::Uuid;

fn generate_uuid() -> String {
    Uuid::new_v4().to_string()
}

fn main() {
    let uuid = generate_uuid();
    println!("{}", uuid);
}
