fn url_encode(input: &str) -> String {
    urlencoding::encode(input).to_string()
}

fn main() {
    let input = "hello world";
    let result = url_encode(input);

    println!("{}", result);
}
