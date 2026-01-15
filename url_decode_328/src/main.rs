fn url_decode(input: &str) -> String {
    urlencoding::decode(input).unwrap().to_string()
}

fn main() {
    let input = "hello%20world";
    let result = url_decode(input);

    println!("{}", result);
}
