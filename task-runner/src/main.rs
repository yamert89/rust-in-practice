use std::env::args_os;
use std::error::Error;
use std::process::Command;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = args_os().skip(1);
    let prog = args
        .next()
        .ok_or("Usage: task-runner <program> [args...]")?;
    let output = Command::new(&prog).args(args.into_iter()).output();
    match output {
        Ok(output) => {
            println!("{}", output.status);
            println!("{}", String::from_utf8_lossy(&output.stdout));
            eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        }
        Err(err) => {
            return Err(format!("Program {} failed: {err}", prog.to_string_lossy()).into());
        }
    }
    Ok(())
}
