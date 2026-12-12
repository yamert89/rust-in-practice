use crossterm::cursor::MoveTo;
use crossterm::terminal::{
    Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use crossterm::{execute, terminal};
use std::error::Error;
use std::io::Stdout;

pub(crate) struct TerminalSession {
    pub(crate) stdout: Stdout,
}

impl TerminalSession {
    pub(crate) fn new() -> Result<Self, Box<dyn Error>> {
        let stdout = std::io::stdout();
        execute!(&stdout, EnterAlternateScreen)?;
        if enable_raw_mode().is_err() {
            execute!(&stdout, LeaveAlternateScreen)?;
            return Err("unable to enable raw mode".into());
        };
        Ok(TerminalSession { stdout })
    }

    pub(crate) fn max_rows() -> std::io::Result<usize> {
        let (_, height) = terminal::size()?;
        Ok(usize::from(height.saturating_sub(2)))
    }

    pub(crate) fn clear(&mut self) -> Result<(), Box<dyn Error>> {
        execute!(self.stdout, Clear(ClearType::All), MoveTo(0, 0))?;
        Ok(())
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        if disable_raw_mode().is_err() {
            eprintln!("unable to disable raw mode");
        }
        if execute!(&self.stdout, LeaveAlternateScreen).is_err() {
            eprintln!("unable to leave terminal");
        }
    }
}
