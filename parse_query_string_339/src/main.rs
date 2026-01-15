use std::collections::HashMap;

fn parse_query_string(query: &str) -> HashMap<String, String> {
    let mut result = HashMap::new();

    let query = query.trim_start_matches('?');

    for pair in query.split('&') {
        if let Some((key, value)) = pair.split_once('=') {
            let decoded_key = urlencoding::decode(key).unwrap().to_string();
            let decoded_value = urlencoding::decode(value).unwrap().to_string();
            result.insert(decoded_key, decoded_value);
        }
    }

    result
}

fn main() {
    let query = "?name=test&id=1";
    let parsed = parse_query_string(query);

    println!("{:?}", parsed);
}
