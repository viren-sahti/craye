use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Mark {
    pub file: String,
    pub line: usize,
    pub col: usize,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Marks {
    marks: HashMap<char, Mark>,
}

impl Marks {
    pub fn new() -> Self {
        Self {
            marks: HashMap::new(),
        }
    }

    pub fn set(&mut self, name: char, mark: Mark) {
        if name.is_ascii_alphabetic() {
            self.marks.insert(name, mark);
        }
    }

    pub fn get(&self, name: char) -> Option<&Mark> {
        self.marks.get(&name)
    }

    pub fn remove(&mut self, name: char) {
        self.marks.remove(&name);
    }

    pub fn list(&self) -> Vec<(char, &Mark)> {
        let mut v: Vec<(char, &Mark)> = self.marks.iter().map(|(k, v)| (*k, v)).collect();
        v.sort_by_key(|(c, _)| *c);
        v
    }

    pub fn list_local(&self, current_file: &str) -> Vec<(char, &Mark)> {
        self.list()
            .into_iter()
            .filter(|(c, m)| c.is_ascii_lowercase() && m.file == current_file)
            .collect()
    }

    pub fn list_global(&self) -> Vec<(char, &Mark)> {
        self.list()
            .into_iter()
            .filter(|(c, _)| c.is_ascii_uppercase())
            .collect()
    }

    pub fn clear_local(&mut self) {
        self.marks.retain(|c, _| c.is_ascii_uppercase());
    }

    pub fn clear_all(&mut self) {
        self.marks.clear();
    }

    pub fn all(&self) -> &HashMap<char, Mark> {
        &self.marks
    }

    pub fn is_empty(&self) -> bool {
        self.marks.is_empty()
    }
}
