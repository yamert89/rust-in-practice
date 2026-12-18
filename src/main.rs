mod scan_error;

use crate::scan_error::ScanError;
use std::collections::HashSet;
use std::env::args_os;
use std::error::Error;
use std::ffi::OsString;
use std::fmt::{Display, Formatter};
use std::fs;
use std::fs::{File, read_dir};
use std::io::{Seek, SeekFrom, Write};
use std::os::unix::fs::MetadataExt;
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

impl Display for DuFile {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:<10} {}", self.size, self.name.to_string_lossy())
    }
}

fn main() -> ExitCode {
    match try_main() {
        Ok((path, size_mode)) => match run(&path, &size_mode) {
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

fn try_main() -> Result<(PathBuf, SizeMode), Box<dyn Error>> {
    let path_arg = args_os().nth(1).ok_or("Укажи путь к каталогу")?;
    let path = PathBuf::from(path_arg);
    let allocated = args_os().nth(2);
    let size_mode = match allocated {
        Some(v) if v.eq("--allocated") => SizeMode::Allocated,
        None => SizeMode::Apparent,
        Some(v) => {
            return Err(format!("Unknown argument: {}", v.to_string_lossy()).into());
        }
    };
    Ok((path, size_mode))
}

fn run(path: &PathBuf, size_mode: &SizeMode) -> Result<Vec<String>, Box<dyn Error>> {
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
        lines.push(du_file.to_string())
    }
    Ok(lines)
}

fn scan_dir(
    path: &PathBuf,
    size_mode: &SizeMode,
    scanned_nodes: &mut HashSet<(u64, u64)>,
) -> Result<Vec<DuFile>, Box<dyn Error>> {
    let read_dir = read_dir(path).map_err(|e| ScanError {
        path: path.clone(),
        source: e,
    })?;
    let mut du_files: Vec<DuFile> = vec![];
    for entry in read_dir {
        match entry {
            Ok(entry) => {
                let entry_path = entry.path();
                let metadata = entry_path.symlink_metadata().map_err(|e| ScanError {
                    path: entry_path.clone(),
                    source: e,
                })?;
                let size: u64;
                if metadata.is_file() {
                    let added = scanned_nodes.insert((metadata.dev(), metadata.ino()));
                    size = match added {
                        true => match size_mode {
                            SizeMode::Allocated => metadata.blocks() * 512,
                            SizeMode::Apparent => metadata.len(),
                        },
                        false => 0,
                    }
                } else if metadata.is_dir() {
                    size = scan_dir(&entry_path, size_mode, scanned_nodes)?
                        .iter()
                        .map(|p| p.size)
                        .sum();
                } else {
                    continue;
                }
                du_files.push(DuFile {
                    name: entry.file_name(),
                    size,
                });
            }
            Err(e) => {
                return Err(ScanError {
                    path: path.clone(),
                    source: e,
                }
                .into());
            }
        }
    }
    Ok(du_files)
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
    let mut lines = run(&path, &SizeMode::Apparent)?;
    lines.sort();
    assert_eq!(
        lines,
        vec!["4          f1", "5          dir", "6          f2"]
    );
    Ok(())
}

#[test]
fn du_sparse() -> Result<(), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().to_path_buf();
    let mut file = File::create(path.join("f1"))?;
    file.write_all([1, 2, 3, 4].as_ref())?;
    file.seek(SeekFrom::Start(1024 * 1024))?;
    file.write_all([1, 2, 3, 4].as_ref())?;
    let files = scan_dir(&path, &SizeMode::Allocated, &mut HashSet::new())?;
    let files2 = scan_dir(&path, &SizeMode::Apparent, &mut HashSet::new())?;
    assert!(files[0].size < files2[0].size);
    Ok(())
}

#[test]
fn links() -> Result<(), Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().to_path_buf();
    fs::write(path.join("f1"), [1, 2, 3, 4].as_ref())?;
    fs::hard_link(path.join("f1"), path.join("f2"))?;
    let files = scan_dir(&path, &SizeMode::Apparent, &mut HashSet::new())?;
    let size: u64 = files.iter().map(|f| f.size).sum();

    assert_eq!(size, 4);
    Ok(())
}
