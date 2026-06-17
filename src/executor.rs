use crate::error::Result;
use crate::gnuplot::process::GnuplotProcess;
use crate::history::HistoryManager;
use crate::parser::{Command, SpecialCommand};

pub struct Executor {
    pub gnuplot: GnuplotProcess,
    pub history: HistoryManager,
}

impl Executor {
    pub fn new(gnuplot: GnuplotProcess, history: HistoryManager) -> Self {
        Self { gnuplot, history }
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
                SpecialCommand::Clear => Ok(None), // REPL handles clear
                SpecialCommand::History { .. } => {
                    let lines = self.history.load()?;
                    let mut out = String::new();
                    for (i, line) in lines.iter().enumerate() {
                        out.push_str(&format!("{:4}  {}\n", i + 1, line));
                    }
                    Ok(Some(out))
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
}
