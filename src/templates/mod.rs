pub mod substitution;

use std::collections::HashMap;

pub struct Template {
    pub _name: String,
    pub script: String,
}

pub struct TemplateRegistry {
    pub templates: HashMap<String, Template>,
}

impl TemplateRegistry {
    pub fn new() -> Self {
        let mut templates = HashMap::new();
        templates.insert(
            "line".to_string(),
            Template {
                _name: "line".to_string(),
                script: "set title '{{title}}'; plot sin(x) title '{{title}}'".to_string(),
            },
        );
        templates.insert(
            "scatter".to_string(),
            Template {
                _name: "scatter".to_string(),
                script: "set title '{{title}}'; plot '{{file}}' with points".to_string(),
            },
        );
        Self { templates }
    }

    pub fn list(&self) -> Vec<String> {
        let mut names: Vec<String> = self.templates.keys().cloned().collect();
        names.sort();
        names
    }

    pub fn get(&self, name: &str) -> Option<String> {
        self.templates.get(name).map(|t| t.script.clone())
    }
}

impl Default for TemplateRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_registry_list() {
        let registry = TemplateRegistry::new();
        let list = registry.list();
        assert!(list.contains(&"line".to_string()));
        assert!(list.contains(&"scatter".to_string()));
    }
}
