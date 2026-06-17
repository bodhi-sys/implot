use crate::config::Config;
use crate::error::Result;
use crate::gnuplot::process::GnuplotProcess;
use crate::history::{resolve_path, HistoryManager};
use crate::parser::{self, Command, SpecialCommand};
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;

pub struct Repl {
    gnuplot: GnuplotProcess,
    history: HistoryManager,
    _config: Config,
}

impl Repl {
    pub fn new(config: Config) -> Result<Self> {
        let gnuplot = GnuplotProcess::new()?;
        let history_path = "~/.implot_history";
        let history = HistoryManager::new(history_path);
        Ok(Self {
            gnuplot,
            history,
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
                    let _ = self.history.append(&line);

                    let cmd = parser::parse(&line);
                    match cmd {
                        Command::Gnuplot(gnu_cmd) => {
                            if let Err(e) = self.gnuplot.send_command(&gnu_cmd) {
                                eprintln!("Gnuplot error: {}", e);
                            } else {
                                match self.gnuplot.read_output() {
                                    Ok(out) => {
                                        if !out.is_empty() {
                                            println!("{}", out);
                                        }
                                    }
                                    Err(e) => eprintln!("Error reading output: {}", e),
                                }
                            }
                        }
                        Command::Special(special) => match special {
                            SpecialCommand::Quit => {
                                println!("Goodbye!");
                                break;
                            }
                            SpecialCommand::Help(topic) => {
                                if let Some(t) = topic {
                                    println!("Showing help for: {}", t);
                                } else {
                                    println!("Available special commands: :help, :quit, :template, :export, :preview, :load, :save, :history, :clear");
                                }
                            }
                            SpecialCommand::Clear => {
                                print!("\x1B[2J\x1B[1;1H");
                            }
                            SpecialCommand::History { .. } => {
                                if let Ok(lines) = self.history.load() {
                                    for (i, line) in lines.iter().enumerate() {
                                        println!("{:4}  {}", i + 1, line);
                                    }
                                }
                            }
                            SpecialCommand::Load { path } => {
                                println!("Loading script from: {}", path);
                                // Implementation would go here
                            }
                            SpecialCommand::Save { path } => {
                                println!("Saving script to: {}", path);
                                // Implementation would go here
                            }
                            _ => println!("Command not yet fully implemented"),
                        },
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
