use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, BufReader, Write};
use std::path::PathBuf;

pub struct HistoryManager {
    path: PathBuf,
}

impl HistoryManager {
    pub fn new(path: &str) -> Self {
        Self {
            path: resolve_path(path),
        }
    }

    #[allow(dead_code)]
    pub fn append(&self, line: &str) -> io::Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)?;
        writeln!(file, "{}", line)?;
        Ok(())
    }

    pub fn load(&self) -> io::Result<Vec<String>> {
        if !self.path.exists() {
            return Ok(vec![]);
        }
        let file = File::open(&self.path)?;
        let reader = BufReader::new(file);
        reader.lines().collect()
    }
}

pub fn resolve_path(path: &str) -> PathBuf {
    if let Some(stripped) = path.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(stripped);
        }
    }
    PathBuf::from(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_history_append_load() {
        let file = NamedTempFile::new().unwrap();
        let path = file.path().to_str().unwrap();
        let hm = HistoryManager::new(path);

        hm.append("plot sin(x)").unwrap();
        hm.append("set title 'test'").unwrap();

        let lines = hm.load().unwrap();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0], "plot sin(x)");
        assert_eq!(lines[1], "set title 'test'");
    }

    #[test]
    fn test_resolve_path() {
        let path = "/tmp/test.txt";
        assert_eq!(resolve_path(path), PathBuf::from(path));
    }
}
