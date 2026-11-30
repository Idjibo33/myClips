use std::{
    io::Write,
    process::{Command, Stdio},
};

fn command(dir: &std::path::Path, args: &[&str], input: &[u8]) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_myclips"))
        .env("XDG_DATA_HOME", dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn protocol_operates_without_a_graphical_display() {
    let dir = tempfile::tempdir().unwrap();
    let output = command(
        dir.path(),
        &["ingest", "text/plain"],
        "Bonjour 🦀".as_bytes(),
    );
    assert!(output.status.success(), "{:?}", output.stderr);
    assert_eq!(
        serde_json::from_slice::<String>(&output.stdout).unwrap(),
        "Stored"
    );
    let stats = command(dir.path(), &["status"], b"");
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&stats.stdout).unwrap()["count"],
        1
    );
    assert!(command(dir.path(), &["toggle-pause"], b"").status.success());
    let paused = command(dir.path(), &["ingest", "text/plain"], b"private");
    assert_eq!(
        serde_json::from_slice::<String>(&paused.stdout).unwrap(),
        "Paused"
    );
    let bridge = command(dir.path(), &["bridge"], b"");
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&bridge.stdout).unwrap()["paused"],
        true
    );
    assert!(!command(dir.path(), &["ingest", "text/plain"], b"\xff")
        .status
        .success());
    assert!(!command(dir.path(), &["ack", "bad-token"], b"")
        .status
        .success());
    assert!(!command(dir.path(), &["unknown"], b"").status.success());
}
