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
