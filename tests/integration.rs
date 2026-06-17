use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn test_integration_quit() {
    // Build the project first to ensure the binary exists
    let build_status = Command::new("cargo")
        .arg("build")
        .status()
        .expect("Failed to run cargo build");
    assert!(build_status.success());

    let mut child = Command::new("./target/debug/implot")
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
