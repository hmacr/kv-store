pub enum Command {
    GET(String),
    PUT(String, String),
    DELETE(String),
    LIST,
    COUNT,
}

pub fn parse(line: String) -> Command {
    let mut parts = line.splitn(2, " ");
    match parts.next().unwrap() {
        "GET" => Command::GET(parts.next().unwrap().to_string()),
        "PUT" => {
            let mut input = parts.next().unwrap().splitn(2, " ");
            Command::PUT(
                input.next().unwrap().to_string(),
                input.next().unwrap().to_string(),
            )
        }
        "DELETE" => Command::DELETE(parts.next().unwrap().to_string()),
        "LIST" => Command::LIST,
        "COUNT" => Command::COUNT,
        _ => panic!("invalid command"),
    }
}
