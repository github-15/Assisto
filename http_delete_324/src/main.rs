use reqwest::blocking::Client;

fn http_delete(url: &str) -> u16 {
    let client = Client::new();

    let response = client
        .delete(url)
        .send()
        .unwrap();

    response.status().as_u16()
}

fn main() {
    let url = "https://jsonplaceholder.typicode.com/posts/1";
    let status = http_delete(url);

    println!("Status: {}", status);
}
