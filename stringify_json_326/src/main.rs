use serde_json::{json, Value};

fn stringify_json(obj: Value) -> String {
    serde_json::to_string(&obj).unwrap()
}

fn main() {
    let obj = json!({
        "a": 1
    });

    let result = stringify_json(obj);
    println!("{}", result);
}
