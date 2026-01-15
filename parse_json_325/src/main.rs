use serde_json::Value;

fn parse_json(input: &str) -> Value {
    serde_json::from_str(input).unwrap()
}

fn main() {
    let json_str = r#"{"a":1}"#;
    let result = parse_json(json_str);

    println!("{}", result);
}
