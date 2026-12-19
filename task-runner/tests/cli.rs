use std::process::Command;

#[test]
fn err() -> std::io::Result<()> {
    let output = Command::new(env!("CARGO_BIN_EXE_task-runner"))
        .arg(&"./no-such-task-runner-program")
        .output()?;
    assert!(!output.status.success());
    Ok(())
}

#[test]
fn success() -> std::io::Result<()> {
    let output = Command::new(env!("CARGO_BIN_EXE_task-runner"))
        .args(["printf", "<%s>\\n", "hello world"])
        .output()?;
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("<hello world>\n"), "{stdout:?}");
    Ok(())
}

#[test]
fn out_and_err() -> std::io::Result<()> {
    let output = Command::new(env!("CARGO_BIN_EXE_task-runner"))
        .args(["sh", "-c", r#"printf "out\n"; printf "err\n" >&2; exit 7"#])
        .output()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success());
    assert!(stdout.contains("out\n"), "{stdout:?}");
    assert!(stderr.contains("err\n"), "{stderr:?}");
    assert!(stdout.contains("exit status: 7"), "{stdout:?}");
    Ok(())
}
