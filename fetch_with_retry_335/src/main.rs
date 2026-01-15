use reqwest::blocking::Client;
use std::{thread, time::Duration};

fn fetch_with_retry(url: &str, retries: u32, delay_ms: u64) -> Result<u16, String> {
    let client = Client::new();

    for attempt in 1..=retries {
        match client.get(url).send() {
            Ok(response) => {
                return Ok(response.status().as_u16());
            }
            Err(err) => {
                if attempt == retries {
                    return Err(format!("Failed after {} retries: {}", retries, err));
                }
                thread::sleep(Duration::from_millis(delay_ms));
            }
        }
    }

    Err("Unexpected error".to_string())
}

fn main() {
    let url = "https://jsonplaceholder.typicode.com/posts";
    let retries = 3;
    let delay = 1000;

    match fetch_with_retry(url, retries, delay) {
        Ok(status) => println!("Response Status: {}", status),
        Err(err) => println!("Error: {}", err),
    }
}
