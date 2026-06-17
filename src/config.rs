use crate::error::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub gnuplot_path: String,
    pub editor_mode: EditorMode,
    pub theme: ThemeConfig,
    pub history_size: usize,
    pub auto_save: bool,
    pub preview_enabled: bool,
    pub custom_templates_dir: String,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum EditorMode {
    Emacs,
    Vi,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ThemeConfig {
    Auto,
    Light,
    Dark,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            gnuplot_path: "gnuplot".to_string(),
            editor_mode: EditorMode::Emacs,
            theme: ThemeConfig::Auto,
            history_size: 1000,
            auto_save: true,
            preview_enabled: true,
            custom_templates_dir: "~/.config/implot/templates".to_string(),
        }
    }
}

impl Config {
    #[allow(dead_code)]
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)
            .map_err(|e| crate::error::ImplotError::Config(e.to_string()))?;
        Ok(config)
    }

    #[allow(dead_code)]
    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| crate::error::ImplotError::Config(e.to_string()))?;
        fs::write(path, content)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_config_default() {
        let config = Config::default();
        assert_eq!(config.gnuplot_path, "gnuplot");
        assert_eq!(config.editor_mode, EditorMode::Emacs);
    }

    #[test]
    fn test_config_save_load() {
        let config = Config {
            gnuplot_path: "/usr/local/bin/gnuplot".to_string(),
            ..Config::default()
        };

        let file = NamedTempFile::new().unwrap();
        config.save_to_file(file.path()).unwrap();

        let loaded = Config::load_from_file(file.path()).unwrap();
        assert_eq!(loaded.gnuplot_path, "/usr/local/bin/gnuplot");
    }
}
