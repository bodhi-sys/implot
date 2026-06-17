use crate::config::Config;
use crate::error::Result;
use crate::executor::Executor;
use crate::gnuplot::process::GnuplotProcess;
use crate::history::{resolve_path, HistoryManager};
use crate::parser::{self, Command, SpecialCommand};
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;

pub struct Repl {
    executor: Executor,
    _config: Config,
}

impl Repl {
    pub fn new(config: Config) -> Result<Self> {
        let gnuplot = GnuplotProcess::new()?;
        let history_path = "~/.implot_history";
        let history = HistoryManager::new(history_path);
        let executor = Executor::new(gnuplot, history);
        Ok(Self {
            executor,
            _config: config,
        })
    }

    pub fn run(&mut self) -> Result<()> {
        let mut rl = DefaultEditor::new()?;
        let history_path = resolve_path("~/.implot_history");
        let _ = rl.load_history(&history_path);

        loop {
            let readline = rl.readline("implot> ");
            match readline {
                Ok(line) => {
                    if line.trim().is_empty() {
                        continue;
                    }
                    rl.add_history_entry(line.as_str())?;

                    let cmd = parser::parse(&line);

                    // Handle Clear specifically in REPL as it affects the terminal state directly
                    if let Command::Special(SpecialCommand::Clear) = &cmd {
                        print!("\x1B[2J\x1B[1;1H");
                        continue;
                    }

                    if let Some(output) = self.executor.execute(cmd)? {
                        println!("{}", output);
                        if output == "Goodbye!" {
                            break;
                        }
                    }
                }
                Err(ReadlineError::Interrupted) => {
                    println!("CTRL-C");
                    break;
                }
                Err(ReadlineError::Eof) => {
                    println!("CTRL-D");
                    break;
                }
                Err(err) => {
                    return Err(err.into());
                }
            }
        }
        let _ = rl.save_history(&history_path);
        Ok(())
    }
}
