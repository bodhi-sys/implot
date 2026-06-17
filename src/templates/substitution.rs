use std::collections::HashMap;

#[allow(dead_code)]
pub fn substitute(script: &str, params: &HashMap<String, String>) -> String {
    let mut result = script.to_string();
    for (key, value) in params {
        let placeholder = format!("{{{{{}}}}}", key);
        result = result.replace(&placeholder, value);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_substitution() {
        let script = "set title '{{title}}'; plot '{{file}}'";
        let mut params = HashMap::new();
        params.insert("title".to_string(), "My Plot".to_string());
        params.insert("file".to_string(), "data.txt".to_string());

        let result = substitute(script, &params);
        assert_eq!(result, "set title 'My Plot'; plot 'data.txt'");
    }

    #[test]
    fn test_substitution_missing() {
        let script = "set title '{{title}}'";
        let params = HashMap::new();
        let result = substitute(script, &params);
        assert_eq!(result, "set title '{{title}}'");
    }
}
