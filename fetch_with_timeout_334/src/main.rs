use reqwest::blocking::Client;
use std::time::Duration;

fn fetch_with_timeout(url: &str, timeout_ms: u64) -> Result<u16, String> {
    let client = Client::builder()
        .timeout(Duration::from_millis(timeout_ms))
        .build()
        .unwrap();

    match client.get(url).send() {
        Ok(response) => Ok(response.status().as_u16()),
        Err(err) => {
            if err.is_timeout() {
                Err("Request timed out".to_string())
            } else {
                Err(err.to_string())
            }
        }
    }
}

fn main() {
    let url = "https://jsonplaceholder.typicode.com/posts";
    let timeout = 5000;

    match fetch_with_timeout(url, timeout) {
        Ok(status) => println!("Response Status: {}", status),
        Err(err) => println!("Error: {}", err),
    }
}
