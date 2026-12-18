use crate::scan_error::ScanError;
use crate::{DuFile, SizeMode};
use std::collections::HashSet;
use std::error::Error;
use std::fs;
use std::fs::{File, read_dir};
use std::io::{Seek, SeekFrom, Write};
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;

pub fn scan_dir(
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
