use reqwest::blocking::Client;
use serde_json::{json, Value};

fn http_put(url: &str, data: Value) -> u16 {
    let client = Client::new();

    let response = client
        .put(url)
        .json(&data)
        .send()
        .unwrap();

    response.status().as_u16()
}

fn main() {
    let url = "https://jsonplaceholder.typicode.com/posts/1";

    let data = json!({
        "name": "updated"
    });

    let status = http_put(url, data);

    println!("Status: {}", status);
}
