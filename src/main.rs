use std::env::{ArgsOs, args_os};
use std::error::Error;
use std::ffi::OsString;
use std::fmt::{Display, Formatter};
use std::fs::read_dir;
use std::path::PathBuf;
use std::str::FromStr;

struct DuFile {
    name: String,
    size: u64,
}

impl Display for DuFile {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:<10} {}", self.size, self.name)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<OsString> = args_os().collect();
    let path_arg = args
        .get(1)
        .ok_or("Please determine a path argument")?
        .to_str()
        .ok_or("Invalid UTF-8 in path")?;
    let path = PathBuf::from_str(path_arg)?;
    if !path.exists() {
        eprintln!("{:?} does not exist", path);
    }
    if !path.is_dir() {
        eprintln!("{:?} is not a directory", path);
    }
    let read_dir = read_dir(path)?;
    let mut du_files: Vec<DuFile> = vec![];
    for entry in read_dir {
        if let Ok(entry) = entry {
            let metadata = entry.path().symlink_metadata()?;
            du_files.push(DuFile {
                name: entry.file_name().into_string().unwrap(),
                size: metadata.len(),
            });
        }
    }
    for du_file in du_files {
        println!("{}", du_file)
    }
    Ok(())
}
