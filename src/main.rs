mod scan;
mod scan_error;

use crate::scan::scan_dir;
use std::collections::HashSet;
use std::env::args_os;
use std::error::Error;
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

struct DuFile {
    name: OsString,
    size: u64,
}

enum SizeMode {
    Apparent,
    Allocated,
}

struct Preferences {
    path: PathBuf,
    size_mode: SizeMode,
    human_readable: bool,
}

fn main() -> ExitCode {
    match read_args() {
        Ok(Preferences {
            path,
            size_mode,
            human_readable,
        }) => match run(&path, &size_mode, human_readable) {
            Ok(lines) => {
                for line in lines {
                    println!("{}", line)
                }
            }
            Err(e) => {
                eprintln!("{}", e);
                return ExitCode::FAILURE;
            }
        },
        Err(err) => {
            eprintln!("{}", err);
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

fn read_args() -> Result<Preferences, Box<dyn Error>> {
    let path_arg = args_os().nth(1).ok_or("Укажи путь к каталогу")?;
    let path = PathBuf::from(path_arg);
    let args: Vec<OsString> = args_os().collect();
    let mut size_mode = SizeMode::Apparent;
    let mut human_readable = false;
    for arg in &args[2..] {
        if arg.eq("--allocated") {
            size_mode = SizeMode::Allocated
        } else if arg.eq("--human-readable") {
            human_readable = true
        } else {
            return Err(format!("Unknown argument: {}", arg.to_string_lossy()).into());
        }
    }
    Ok(Preferences {
        path,
        size_mode,
        human_readable,
    })
}

fn run(
    path: &PathBuf,
    size_mode: &SizeMode,
    human_readable: bool,
) -> Result<Vec<String>, Box<dyn Error>> {
    if !path.exists() {
        eprintln!("{:?} does not exist", path);
    }
    if !path.is_dir() {
        eprintln!("{:?} is not a directory", path);
    }
    let mut scanned_nodes: HashSet<(u64, u64)> = HashSet::new();
    let mut du_files = scan_dir(&path, size_mode, &mut scanned_nodes)?;
    du_files.sort_by(|a, b| b.size.cmp(&a.size));
    let mut lines = vec![];
    for du_file in du_files {
        let size = if human_readable {
            format_size(du_file.size)
        } else {
            du_file.size.to_string()
        };
        lines.push(format!("{:<10} {}", size, du_file.name.to_string_lossy()));
    }
    Ok(lines)
}

const UNITS: [&str; 7] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];

fn format_size(bytes: u64) -> String {
    let mut dividend = bytes as f64;
    let mut idx = 0;
    while dividend >= 1024.0 {
        dividend /= 1024.0;
        idx += 1;
    }
    let value = format!("{:.1}", dividend);
    format!("{} {}", value.trim_end_matches(".0"), UNITS[idx])
}

#[test]
fn du() -> Result<(), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().to_path_buf();
    fs::write(path.join("f1"), [1, 2, 3, 4].as_ref())?;
    fs::write(path.join("f2"), [1, 2, 3, 4, 5, 6].as_ref())?;
    let inner = path.join("dir");
    fs::create_dir(&inner)?;
    fs::write(inner.join("f3"), [1, 2, 3, 4, 5].as_ref())?;
    let mut lines = run(&path, &SizeMode::Apparent, false)?;
    assert_eq!(
        lines,
        vec!["6          f2", "5          dir", "4          f1"]
    );
    Ok(())
}

#[test]
fn format_s() {
    assert_eq!(format_size(1000), "1000 B");
    assert_eq!(format_size(1950), "1.9 KiB");
    assert_eq!(format_size(0), "0 B");
    assert_eq!(format_size(1024 * 1024 * 1024 * 1024 + 100), "1 TiB");
}
