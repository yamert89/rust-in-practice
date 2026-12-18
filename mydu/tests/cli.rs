use std::process::Command;

#[test]
fn missing_directory_exits_with_failure() -> std::io::Result<()> {
    let dir = tempfile::tempdir()?;
    let missing = dir.path().join("missing");

    let output = Command::new(env!("CARGO_BIN_EXE_mydu"))
        .arg(&missing)
        .output()?;

    assert!(!output.status.success());
    Ok(())
}
