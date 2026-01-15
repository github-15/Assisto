use reqwest::blocking::Client;

fn http_options(url: &str) -> Vec<String> {
    let client = Client::new();

    let response = client
        .request(reqwest::Method::OPTIONS, url)
        .send()
        .unwrap();

    if let Some(allow) = response.headers().get("allow") {
        allow
            .to_str()
            .unwrap_or("")
            .split(',')
            .map(|m| m.trim().to_string())
            .collect()
    } else {
        Vec::new()
    }
}

fn main() {
    let url = "https://jsonplaceholder.typicode.com/posts";

    let allowed_methods = http_options(url);

    println!("Allowed Methods: {:?}", allowed_methods);
}
