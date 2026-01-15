use reqwest::blocking::get;
use std::fs::File;
use std::io::{self, copy};
use std::path::Path;

fn download_file(url: &str, save_path: &str) -> Result<String, String> {
    let mut response = get(url).map_err(|e| e.to_string())?;

    let path = Path::new(save_path);
    let mut file = File::create(path).map_err(|e| e.to_string())?;

    copy(&mut response, &mut file).map_err(|e| e.to_string())?;

    Ok(save_path.to_string())
}

fn main() {
    let url = "https://www.w3.org/WAI/ER/tests/xhtml/testfiles/resources/pdf/dummy.pdf";
    let save_path = "downloaded_file.pdf";

    match download_file(url, save_path) {
        Ok(path) => println!("File saved to: {}", path),
        Err(err) => println!("Error: {}", err),
    }
}
