use reqwest::blocking::get;
use serde_json::Value;

fn http_get(url: &str) -> (u16, Value) {
    let response = get(url).unwrap();
    let status = response.status().as_u16();
    let data: Value = response.json().unwrap();
    (status, data)
}

fn main() {
    let url = "https://jsonplaceholder.typicode.com/posts/1";
    let (status, data) = http_get(url);

    println!("Status: {}", status);
    println!("Data: {}", data);
}
