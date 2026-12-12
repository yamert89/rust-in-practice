use std::env::args_os;
use std::error::Error;
use std::ffi::OsString;
use std::fmt::{Display, Formatter};
use std::fs;
use std::fs::read_dir;
use std::path::PathBuf;

struct DuFile {
    name: OsString,
    size: u64,
}

impl Display for DuFile {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:<10} {}", self.size, self.name.to_string_lossy())
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let path_arg = args_os().nth(1).ok_or("Укажи путь к каталогу")?;
    let path = PathBuf::from(path_arg);
    let lines = run(&path)?;
    for line in lines {
        println!("{}", line)
    }
    Ok(())
}

fn run(path: &PathBuf) -> Result<Vec<String>, Box<dyn Error>> {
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
            if !metadata.is_file() {
                continue;
            }
            du_files.push(DuFile {
                name: entry.file_name(),
                size: metadata.len(),
            });
        }
    }
    let mut lines = vec![];
    for du_file in du_files {
        lines.push(du_file.to_string())
    }
    Ok(lines)
}

#[test]
fn du() -> Result<(), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().to_path_buf();
    fs::write(path.join("f1"), [1, 2, 3, 4].as_ref())?;
    fs::write(path.join("f2"), [1, 2, 3, 4, 5, 6].as_ref())?;
    let mut lines = run(&path)?;
    lines.sort();
    assert_eq!(lines, vec!["4          f1", "6          f2"]);
    Ok(())
}
