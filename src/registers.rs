use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Register {
    Linewise(Vec<String>),
    Charwise(String),
}

impl Register {
    pub fn as_string(&self) -> String {
        match self {
            Register::Linewise(lines) => lines.join("\n"),
            Register::Charwise(s) => s.clone(),
        }
    }

    pub fn is_linewise(&self) -> bool {
        matches!(self, Register::Linewise(_))
    }

    pub fn is_empty(&self) -> bool {
        match self {
            Register::Linewise(lines) => lines.is_empty() || lines.iter().all(String::is_empty),
            Register::Charwise(s) => s.is_empty(),
        }
    }

    pub fn lines(&self) -> Vec<String> {
        match self {
            Register::Linewise(lines) => lines.clone(),
            Register::Charwise(s) => s.split('\n').map(String::from).collect(),
        }
    }

    pub fn byte_len(&self) -> usize {
        match self {
            Register::Linewise(lines) => lines.iter().map(String::len).sum(),
            Register::Charwise(s) => s.len(),
        }
    }
}

pub struct Registers {
    named: std::collections::HashMap<char, Register>,
    unnamed: Option<Register>,
    system: Option<Register>,
}

impl Registers {
    pub fn new() -> Self {
        Self {
            named: std::collections::HashMap::new(),
            unnamed: None,
            system: None,
        }
    }

    pub fn set(&mut self, name: Option<char>, content: Register) {
        self.unnamed = Some(content.clone());
        match name {
            Some('+' | '*') => {
                self.system = Some(content);
            }
            Some(c) if c.is_ascii_lowercase() => {
                self.named.insert(c, content);
            }
            Some(c) if c.is_ascii_uppercase() => {
                let lower = c.to_ascii_lowercase();
                if let Some(existing) = self.named.get(&lower).cloned() {
                    let merged = match (existing, &content) {
                        (Register::Linewise(mut a), Register::Linewise(b)) => {
                            a.extend(b.iter().cloned());
                            Register::Linewise(a)
                        }
                        (Register::Charwise(mut a), Register::Charwise(b)) => {
                            a.push_str(b);
                            Register::Charwise(a)
                        }
                        (_, b) => b.clone(),
                    };
                    self.named.insert(lower, merged);
                } else {
                    self.named.insert(lower, content);
                }
            }
            _ => {}
        }
    }

    pub fn get(&self, name: Option<char>) -> Option<Register> {
        match name {
            Some('+' | '*') => self.system.clone(),
            Some(c) if c.is_ascii_lowercase() => self.named.get(&c).cloned(),
            Some(c) if c.is_ascii_uppercase() => {
                self.named.get(&c.to_ascii_lowercase()).cloned()
            }
            Some(_) => None,
            None => self.unnamed.clone(),
        }
    }

    pub fn get_unnamed(&self) -> Option<&Register> {
        self.unnamed.as_ref()
    }

    pub fn remove(&mut self, name: char) {
        if name == '+' || name == '*' {
            self.system = None;
        } else if name.is_ascii_lowercase() {
            self.named.remove(&name);
        } else if name.is_ascii_uppercase() {
            self.named.remove(&name.to_ascii_lowercase());
        }
    }

    pub fn clear(&mut self) {
        self.named.clear();
        self.unnamed = None;
        self.system = None;
    }

    pub fn list(&self) -> Vec<(char, Register)> {
        let mut v: Vec<(char, Register)> = self
            .named
            .iter()
            .map(|(k, r)| (*k, r.clone()))
            .collect();
        v.sort_by_key(|(c, _)| *c);
        v
    }

    pub fn list_with_unnamed(&self) -> Vec<(Option<char>, Register)> {
        let mut v: Vec<(Option<char>, Register)> = Vec::new();
        if let Some(r) = &self.unnamed {
            v.push((None, r.clone()));
        }
        for (c, r) in self.list() {
            v.push((Some(c), r));
        }
        if let Some(r) = &self.system {
            v.push((Some('+'), r.clone()));
        }
        v
    }
}

impl Default for Registers {
    fn default() -> Self {
        Self::new()
    }
}