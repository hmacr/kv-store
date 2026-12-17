mod command;
mod store;

use command::Command;
use std::io::{self, BufRead};
use store::Store;

// TODO (kv-basics): implement per the lesson description.

fn main() {
    let mut store = Store::new();
    let stdin = io::stdin();

    for line in stdin.lock().lines() {
        let l = line.unwrap();
        if l.is_empty() {
            continue;
        }
        let cmd = command::parse(l);
        match cmd {
            Command::GET(key) => println!("{}", store.get(&key)),
            Command::PUT(key, value) => {
                store.put(&key, &value);
                println!("OK");
            }
            Command::DELETE(key) => {
                store.delete(&key);
                println!("OK");
            }
            Command::LIST => {
                store
                    .list()
                    .iter()
                    .for_each(|item| println!("{}={}", item.0, item.1));
            }
            Command::COUNT => println!("{}", store.count()),
        }
    }
}
