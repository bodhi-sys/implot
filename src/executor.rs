use crate::error::Result;
use crate::gnuplot::process::GnuplotProcess;
use crate::history::{resolve_path, HistoryManager};
use crate::parser::{Command, SpecialCommand, TemplateOp};
use crate::templates::substitution::substitute;
use crate::templates::TemplateRegistry;
use std::collections::HashMap;
use std::fs;

pub struct Executor {
    pub gnuplot: GnuplotProcess,
    pub history: HistoryManager,
    pub templates: TemplateRegistry,
}

impl Executor {
    pub fn new(gnuplot: GnuplotProcess, history: HistoryManager) -> Self {
        Self {
            gnuplot,
            history,
            templates: TemplateRegistry::new(),
        }
    }

    pub fn execute(&mut self, cmd: Command) -> Result<Option<String>> {
        match cmd {
            Command::Gnuplot(gnu_cmd) => {
                self.gnuplot.send_command(&gnu_cmd)?;
                let output = self.gnuplot.read_output()?;
                if output.is_empty() {
                    Ok(None)
                } else {
                    Ok(Some(output))
                }
            }
            Command::Special(special) => match special {
                SpecialCommand::Quit => Ok(Some("Goodbye!".to_string())),
                SpecialCommand::Help(topic) => {
                    if let Some(t) = topic {
                        Ok(Some(format!("Showing help for: {}", t)))
                    } else {
                        Ok(Some("Available special commands: :help, :quit, :template, :export, :preview, :load, :save, :history, :clear".to_string()))
                    }
                }
                SpecialCommand::Clear => Ok(None),
                SpecialCommand::History { pattern } => {
                    let lines = self.history.load()?;
                    let mut out = String::new();
                    for (i, line) in lines.iter().enumerate() {
                        if let Some(ref p) = pattern {
                            if !line.contains(p) {
                                continue;
                            }
                        }
                        out.push_str(&format!("{:4}  {}\n", i + 1, line));
                    }
                    Ok(Some(out))
                }
                SpecialCommand::Load { path } => {
                    let resolved = resolve_path(&path);
                    let content = fs::read_to_string(resolved)?;
                    for line in content.lines() {
                        if !line.trim().is_empty() && !line.starts_with('#') {
                            self.gnuplot.send_command(line)?;
                        }
                    }
                    Ok(Some(format!("Loaded and executed: {}", path)))
                }
                SpecialCommand::Save { path } => {
                    let resolved = resolve_path(&path);
                    let lines = self.history.load()?;
                    fs::write(resolved, lines.join("\n"))?;
                    Ok(Some(format!("Saved history to: {}", path)))
                }
                SpecialCommand::Template(op) => match op {
                    TemplateOp::List => {
                        let list = self.templates.list();
                        Ok(Some(format!("Available templates: {}", list.join(", "))))
                    }
                    TemplateOp::Load(name) => {
                        if let Some(script) = self.templates.get(&name) {
                            // Basic implementation: use defaults for sin(x) etc.
                            // In a full implementation, we'd prompt for these.
                            let mut params = HashMap::new();
                            params.insert("title".to_string(), format!("Template {}", name));
                            params.insert("file".to_string(), "data.dat".to_string());
                            let instantiated = substitute(&script, &params);
                            for line in instantiated.split(';') {
                                self.gnuplot.send_command(line.trim())?;
                            }
                            Ok(Some(format!("Template '{}' applied.", name)))
                        } else {
                            Ok(Some(format!("Template '{}' not found", name)))
                        }
                    }
                },
                SpecialCommand::Export { format, path } => {
                    let term = match format.as_str() {
                        "png" => "pngcairo",
                        "svg" => "svg",
                        "pdf" => "pdfcairo",
                        "dumb" => "dumb",
                        _ => {
                            return Ok(Some(format!(
                                "Unsupported format: {}. Supported: png, svg, pdf, dumb",
                                format
                            )))
                        }
                    };
                    self.gnuplot
                        .send_command(&format!("set terminal {}", term))?;
                    self.gnuplot
                        .send_command(&format!("set output '{}'", resolve_path(&path).display()))?;
                    self.gnuplot.send_command("replot")?;
                    self.gnuplot.send_command("set output")?;
                    Ok(Some(format!("Exported to {} as {}", path, format)))
                }
                _ => Ok(Some("Command not yet fully implemented".to_string())),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_executor_help() {
        let gnuplot = GnuplotProcess::new().unwrap();
        let file = NamedTempFile::new().unwrap();
        let history = HistoryManager::new(file.path().to_str().unwrap());
        let mut executor = Executor::new(gnuplot, history);

        let res = executor
            .execute(Command::Special(SpecialCommand::Help(None)))
            .unwrap();
        assert!(res.unwrap().contains("Available special commands"));
    }

    #[test]
    fn test_executor_history_pattern() {
        let gnuplot = GnuplotProcess::new().unwrap();
        let file = NamedTempFile::new().unwrap();
        let history = HistoryManager::new(file.path().to_str().unwrap());
        history.append("plot sin(x)").unwrap();
        history.append("set title 'test'").unwrap();
        let mut executor = Executor::new(gnuplot, history);

        let res = executor
            .execute(Command::Special(SpecialCommand::History {
                pattern: Some("sin".to_string()),
            }))
            .unwrap();
        let out = res.unwrap();
        assert!(out.contains("plot sin(x)"));
        assert!(!out.contains("set title"));
    }

    #[test]
    fn test_executor_template_list() {
        let gnuplot = GnuplotProcess::new().unwrap();
        let file = NamedTempFile::new().unwrap();
        let history = HistoryManager::new(file.path().to_str().unwrap());
        let mut executor = Executor::new(gnuplot, history);

        let res = executor
            .execute(Command::Special(SpecialCommand::Template(TemplateOp::List)))
            .unwrap();
        assert!(res.unwrap().contains("line, scatter"));
    }
}
