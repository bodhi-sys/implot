pub mod substitution;

#[allow(dead_code)]
pub struct Template {
    pub name: String,
    pub script: String,
}

#[allow(dead_code)]
pub struct TemplateRegistry {
    pub templates: Vec<Template>,
}

impl TemplateRegistry {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self { templates: vec![] }
    }
}

impl Default for TemplateRegistry {
    fn default() -> Self {
        Self::new()
    }
}
