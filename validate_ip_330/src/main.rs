use std::net::IpAddr;

fn is_valid_ip(ip: &str) -> bool {
    ip.parse::<IpAddr>().is_ok()
}

fn main() {
    let input = "192.168.1.1";
    let result = is_valid_ip(input);

    println!("{}", result);
}
