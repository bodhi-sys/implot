use crate::completion::ImplotCompleter;
use crate::config::{Config, EditorMode};
use crate::error::Result;
use crate::executor::Executor;
use crate::gnuplot::process::GnuplotProcess;
use crate::history::{resolve_path, HistoryManager};
use crate::parser::{self, Command, SpecialCommand};
use rustyline::error::ReadlineError;
use rustyline::{
    Completer, Config as RustylineConfig, Editor, Helper, Highlighter, Hinter, Validator,
};

#[derive(Helper, Completer, Highlighter, Hinter, Validator)]
struct ImplotHelper {
    #[rustyline(Completer)]
    completer: ImplotCompleter,
}

pub struct Repl {
    executor: Executor,
    config: Config,
}

impl Repl {
    pub fn new(config: Config) -> Result<Self> {
        let gnuplot = GnuplotProcess::new()?;
        let history_path = "~/.implot_history";
        let history = HistoryManager::new(history_path);
        let executor = Executor::new(gnuplot, history);
        Ok(Self { executor, config })
    }

    pub fn run(&mut self) -> Result<()> {
        let rl_config = RustylineConfig::builder()
            .edit_mode(match self.config.editor_mode {
                EditorMode::Emacs => rustyline::EditMode::Emacs,
                EditorMode::Vi => rustyline::EditMode::Vi,
            })
            .max_history_size(self.config.history_size)?
            .build();

        let mut rl: Editor<ImplotHelper, _> = Editor::with_config(rl_config)?;
        let helper = ImplotHelper {
            completer: ImplotCompleter::new(),
        };
        rl.set_helper(Some(helper));

        let history_path = resolve_path("~/.implot_history");
        let _ = rl.load_history(&history_path);

        loop {
            // Using color for the prompt: \x1b[1;32m is bold green
            let readline = rl.readline("\x1b[1;32mimplot>\x1b[0m ");
            match readline {
                Ok(line) => {
                    if line.trim().is_empty() {
                        continue;
                    }
                    rl.add_history_entry(line.as_str())?;

                    if self.config.auto_save {
                        let _ = rl.save_history(&history_path);
                    }

                    let cmd = parser::parse(&line);

                    if let Command::Special(SpecialCommand::Clear) = &cmd {
                        print!("\x1B[2J\x1B[1;1H");
                        continue;
                    }

                    match self.executor.execute(cmd) {
                        Ok(Some(output)) => {
                            println!("{}", output);
                            if output == "Goodbye!" {
                                break;
                            }
                        }
                        Ok(None) => (),
                        Err(e) => {
                            // \x1b[1;31m is bold red
                            eprintln!("\x1b[1;31merror:\x1b[0m {}", e);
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
