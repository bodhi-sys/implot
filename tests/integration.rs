use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn test_integration_quit() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_implot"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn implot binary");

    let mut stdin = child.stdin.take().expect("Failed to open stdin");
    writeln!(stdin, ":quit").expect("Failed to write to stdin");

    let status = child.wait().expect("Failed to wait for child");
    assert!(status.success());
}

#[test]
fn test_integration_help() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_implot"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn implot binary");

    {
        let mut stdin = child.stdin.take().expect("Failed to open stdin");
        writeln!(stdin, ":help").expect("Failed to write to stdin");
        writeln!(stdin, ":quit").expect("Failed to write to stdin");
    }

    let mut stdout = child.stdout.take().expect("Failed to open stdout");
    let mut output = String::new();
    use std::io::Read;
    stdout
        .read_to_string(&mut output)
        .expect("Failed to read stdout");

    let status = child.wait().expect("Failed to wait for child");
    assert!(status.success());
    assert!(output.contains("Available special commands"));
}

#[test]
fn test_integration_preview_toggle() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_implot"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn implot binary");

    {
        let mut stdin = child.stdin.take().expect("Failed to open stdin");
        writeln!(stdin, ":preview off").expect("Failed to write to stdin");
        writeln!(stdin, ":preview on").expect("Failed to write to stdin");
        writeln!(stdin, ":quit").expect("Failed to write to stdin");
    }

    let mut stdout = child.stdout.take().expect("Failed to open stdout");
    let mut output = String::new();
    use std::io::Read;
    stdout
        .read_to_string(&mut output)
        .expect("Failed to read stdout");

    let status = child.wait().expect("Failed to wait for child");
    assert!(status.success());
    assert!(output.contains("Preview window disabled"));
    assert!(output.contains("Preview window enabled"));
}
