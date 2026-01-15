use reqwest::blocking::Client;
use std::collections::HashMap;

fn http_head(url: &str) -> (u16, HashMap<String, String>) {
    let client = Client::new();

    let response = client
        .head(url)
        .send()
        .unwrap();

    let status = response.status().as_u16();

    let mut headers_map = HashMap::new();
    for (key, value) in response.headers().iter() {
        headers_map.insert(
            key.to_string(),
            value.to_str().unwrap_or("").to_string(),
        );
    }

    (status, headers_map)
}

fn main() {
    let url = "https://jsonplaceholder.typicode.com/posts";

    let (status, headers) = http_head(url);

    println!("Status: {}", status);
    println!("Headers:");
    for (key, value) in headers {
        println!("{}: {}", key, value);
    }
}
