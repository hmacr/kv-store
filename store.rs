use std::collections;

pub struct Store {
    data: collections::HashMap<String, String>,
}

impl Store {
    pub fn new() -> Self {
        Self {
            data: collections::HashMap::new(),
        }
    }

    pub fn get(&self, key: &str) -> &str {
        self.data.get(key).map(String::as_str).unwrap_or("<nil>")
    }

    pub fn put(&mut self, key: &str, value: &str) {
        self.data.insert(String::from(key), String::from(value));
    }

    pub fn delete(&mut self, key: &str) {
        self.data.remove(key);
    }

    pub fn list(&self) -> Vec<(&str, &str)> {
        self.data
            .iter()
            .map(|item| (item.0.as_str(), item.1.as_str()))
            .collect()
    }

    pub fn count(&self) -> usize {
        self.data.len()
    }
}
