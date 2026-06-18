use thiserror::Error;

#[derive(Error, Debug)]
pub enum ImplotError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Gnuplot error: {0}")]
    #[allow(dead_code)]
    Gnuplot(String),

    #[error("Config error: {0}")]
    #[allow(dead_code)]
    Config(String),

    #[error("Readline error: {0}")]
    Readline(#[from] rustyline::error::ReadlineError),

    #[error("Anyhow error: {0}")]
    Anyhow(#[from] anyhow::Error),
}

pub type Result<T> = std::result::Result<T, ImplotError>;
