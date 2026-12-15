use serde_json::{Value, json};
use std::collections::BTreeSet;

#[derive(Default)]
pub struct Log {
    rules: BTreeSet<&'static str>,
    results: Vec<Value>,
}

fn uri(path: &str) -> String {
    let path = path.replace('\\', "/");
    path.trim_start_matches("./")
        .bytes()
        .map(|b| match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

impl Log {
    pub fn add(&mut self, id: &'static str, level: &str, file: &str, message: String) {
        self.rules.insert(id);
        self.results
            .push(json!({"ruleId":id,"level":level,"message":{"text":message},
 "locations":[{"physicalLocation":{"artifactLocation":{"uri":uri(file)}}}]}));
    }

    pub fn print(&self, tool: &str) {
        let rules: Vec<_> = self.rules.iter().map(|id| json!({"id":id})).collect();
        println!(
            "{}",
            json!({"$schema":"https://docs.oasis-open.org/sarif/sarif/v2.1.0/errata01/os/schemas/sarif-schema-2.1.0.json",
 "version":"2.1.0","runs":[{"tool":{"driver":{"name":tool,"rules":rules}},"results":self.results}]})
        );
    }
}
