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
    pub preview_enabled: bool,
}

impl Executor {
    pub fn new(gnuplot: GnuplotProcess, history: HistoryManager) -> Self {
        Self {
            gnuplot,
            history,
            templates: TemplateRegistry::new(),
            preview_enabled: true,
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
                SpecialCommand::Help(topic) => Ok(Some(self.get_help(topic))),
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
                SpecialCommand::Preview { _toggle } => {
                    self.preview_enabled = _toggle;
                    if self.preview_enabled {
                        Ok(Some("Preview window enabled.".to_string()))
                    } else {
                        self.gnuplot.send_command("set terminal unknown")?;
                        Ok(Some("Preview window disabled.".to_string()))
                    }
                }
            },
        }
    }

    fn get_help(&self, topic: Option<String>) -> String {
        match topic.as_deref() {
            Some("quit") | Some("exit") => {
                ":quit / :exit - Exit the implot application.".to_string()
            }
            Some("help") => {
                ":help [topic] - Show help for implot commands or Gnuplot topics.".to_string()
            }
            Some("clear") => ":clear - Clear the terminal screen.".to_string(),
            Some("template") => {
                ":template [name] - List available templates or load a specific one by name."
                    .to_string()
            }
            Some("export") => {
                ":export <format> <filename> - Export the current plot (png, svg, pdf, dumb)."
                    .to_string()
            }
            Some("preview") => ":preview [on|off] - Toggle the Gnuplot preview window.".to_string(),
            Some("load") => {
                ":load <file> - Load and execute Gnuplot commands from a file.".to_string()
            }
            Some("save") => {
                ":save <file> - Save the current session history to a file.".to_string()
            }
            Some("history") => {
                ":history [pattern] - Show command history, optionally filtered by a pattern."
                    .to_string()
            }
            _ => "Available special commands:\n\
                  :help [topic]     Show this help or help for a specific command\n\
                  :template [name]  List or load plot templates\n\
                  :export <fmt> <f> Export plot to file (png, svg, pdf, dumb)\n\
                  :preview [on|off] Toggle plot preview window\n\
                  :load <file>      Execute commands from a script file\n\
                  :save <file>      Save history to a file\n\
                  :history [patt]   Show session history\n\
                  :clear            Clear screen\n\
                  :quit             Exit implot\n\n\
                  Any other input is sent directly to Gnuplot."
                .to_string(),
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
