use reqwest::blocking::Client;
use serde_json::{json, Value};

fn http_post(url: &str, data: Value) -> (u16, Value) {
    let client = Client::new();

    let response = client
        .post(url)
        .json(&data)
        .send()
        .unwrap();

    let status = response.status().as_u16();
    let response_data: Value = response.json().unwrap();

    (status, response_data)
}

fn main() {
    let url = "https://jsonplaceholder.typicode.com/posts";

    let data = json!({
        "name": "test"
    });

    let (status, response) = http_post(url, data);

    println!("Status: {}", status);
    println!("Data: {}", response);
}
