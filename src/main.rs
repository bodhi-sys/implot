mod completion;
mod config;
mod error;
mod executor;
mod gnuplot;
mod history;
mod parser;
mod repl;
mod templates;

use config::Config;
use repl::Repl;

fn main() -> crate::error::Result<()> {
    let config = Config::default();
    let mut repl = Repl::new(config)?;
    repl.run()?;
    Ok(())
}
