use std::fmt::{Display, Formatter};
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub(crate) struct ScanError {
    pub(crate) path: PathBuf,
    pub(crate) source: io::Error,
}

impl std::error::Error for ScanError {}

impl Display for ScanError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.source)
    }
}
