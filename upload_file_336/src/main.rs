use reqwest::blocking::{Client, multipart};
use std::fs::File;
use std::path::Path;

fn upload_file(url: &str, file_path: &str) -> Result<u16, String> {
    let client = Client::new();

    let file = File::open(file_path)
        .map_err(|e| format!("Failed to open file: {}", e))?;

    let file_name = Path::new(file_path)
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_string();

    let form = multipart::Form::new()
        .part(
            "file",
            multipart::Part::reader(file)
                .file_name(file_name)
                .mime_str("application/octet-stream")
                .unwrap(),
        );

    let response = client
        .post(url)
        .multipart(form)
        .send()
        .map_err(|e| e.to_string())?;

    Ok(response.status().as_u16())
}

fn main() {
    let url = "https://httpbin.org/post"; // test upload endpoint
    let file_path = "test.txt"; // make sure this file exists

    match upload_file(url, file_path) {
        Ok(status) => println!("Status: {}", status),
        Err(err) => println!("Error: {}", err),
    }
}
