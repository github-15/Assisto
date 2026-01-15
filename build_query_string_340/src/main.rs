use std::collections::HashMap;

fn build_query_string(params: &HashMap<String, String>) -> String {
    params
        .iter()
        .map(|(key, value)| {
            format!(
                "{}={}",
                urlencoding::encode(key),
                urlencoding::encode(value)
            )
        })
        .collect::<Vec<String>>()
        .join("&")
}

fn main() {
    let mut params = HashMap::new();
    params.insert("name".to_string(), "test".to_string());
    params.insert("id".to_string(), "1".to_string());

    let query_string = build_query_string(&params);
    println!("{}", query_string);
}
