use std::env::args_os;
use std::error::Error;
use std::ffi::OsString;
use std::process::Command;

struct Program {
    command: OsString,
    args: Vec<OsString>,
}

const SEPARATOR: &str = ":::";

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = args_os().skip(1);
    let err = "Usage: task-runner <command> <args>";
    //eprintln!("args.len={}", args.len());
    if args.len() == 0 {
        return Err(err.into());
    }
    let mut programs: Vec<Program> = vec![];
    //eprintln!("before cycle");
    while let Some(prog) = args.next() {
        //eprintln!("prog: {}", prog.to_string_lossy());
        if prog == SEPARATOR {
            return Err(format!("Separator in unexpected place. {}", err).into());
        }
        let mut command_args = Vec::new();
        for arg in args.by_ref() {
            if arg == SEPARATOR {
                break;
            }
            command_args.push(arg);
        }
        programs.push(Program {
            command: prog,
            args: command_args,
        });
    }
    if args_os().last().unwrap() == SEPARATOR {
        return Err(format!("Empty task found. {}", err).into());
    }
    for program in programs {
        let output = Command::new(&program.command).args(&program.args).output();
        match output {
            Ok(output) => {
                println!("{}", output.status);
                println!("{}", String::from_utf8_lossy(&output.stdout));
                eprintln!("{}", String::from_utf8_lossy(&output.stderr));
            }
            Err(err) => {
                return Err(format!(
                    "Program {} failed: {err}",
                    program.command.to_string_lossy()
                )
                .into());
            }
        }
    }

    Ok(())
}
