use reqwest::blocking::get;
use std::fs::File;
use std::io::{copy, Write};

fn stream_download<W: Write>(url: &str, mut writer: W) -> Result<(), String> {
    let mut response = get(url).map_err(|e| e.to_string())?;
    copy(&mut response, &mut writer).map_err(|e| e.to_string())?;
    Ok(())
}

fn main() {
    let url = "https://www.w3.org/WAI/ER/tests/xhtml/testfiles/resources/pdf/dummy.pdf";
    let file = File::create("streamed_download.pdf")
        .map_err(|e| e.to_string())
        .unwrap();

    match stream_download(url, file) {
        Ok(_) => println!("Download completed successfully"),
        Err(err) => println!("Error: {}", err),
    }
}
