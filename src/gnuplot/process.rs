use std::io::{self, BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

pub struct GnuplotProcess {
    child: Child,
    stdout_reader: BufReader<std::process::ChildStdout>,
    stderr_reader: BufReader<std::process::ChildStderr>,
}

impl GnuplotProcess {
    pub fn new() -> io::Result<Self> {
        let mut child = Command::new("gnuplot")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| io::Error::other("Failed to open stdout"))?;
        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| io::Error::other("Failed to open stderr"))?;

        Ok(Self {
            child,
            stdout_reader: BufReader::new(stdout),
            stderr_reader: BufReader::new(stderr),
        })
    }

    pub fn send_command(&mut self, command: &str) -> io::Result<()> {
        let stdin = self
            .child
            .stdin
            .as_mut()
            .ok_or_else(|| io::Error::other("Failed to open stdin"))?;
        writeln!(stdin, "{}", command)?;
        stdin.flush()?;
        Ok(())
    }

    pub fn read_output(&mut self) -> io::Result<String> {
        self.send_command("print 'END_OF_COMMAND'")?;

        let mut output = String::new();
        loop {
            let mut line = String::new();
            let bytes_read = self.stderr_reader.read_line(&mut line)?;
            if bytes_read == 0 {
                // EOF reached unexpectedly
                break;
            }
            if line.trim() == "END_OF_COMMAND" {
                break;
            }
            output.push_str(&line);
        }
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gnuplot_spawn() {
        let gp = GnuplotProcess::new();
        assert!(gp.is_ok());
    }

    #[test]
    fn test_gnuplot_command() {
        let mut gp = GnuplotProcess::new().unwrap();
        gp.send_command("print 'hello'").unwrap();
        let output = gp.read_output().unwrap();
        assert!(output.contains("hello"));
    }
}
