use crate::parser::{parse_stat, parse_status, read_stat, read_status};
use crate::proc::Proc;
use crate::terminal::TerminalSession;
use crossterm::event;
use crossterm::event::KeyCode;
use std::collections::HashSet;
use std::error::Error;
use std::fs;
use std::io::{Stdout, Write};
use std::time::{Duration, Instant};

enum SortMode {
    Pid,
    Cpu,
    Memory,
}

fn main() -> Result<(), Box<dyn Error>> {
    let ticks_per_second = unsafe { libc::sysconf(libc::_SC_CLK_TCK) } as f64;
    if ticks_per_second < 0.0 {
        return Err("unable to determine ticks per second".into());
    }
    let mut term = TerminalSession::new()?;
    run(&mut term, ticks_per_second)
}

fn run(term: &mut TerminalSession, ticks_per_second: f64) -> Result<(), Box<dyn Error>> {
    let interval = Duration::from_secs(1);
    let mut snapshot_time = Instant::now();
    let mut snapshot_1: HashSet<Proc> = HashSet::from_iter(get_processes()?);
    let mut next_refresh = snapshot_time + interval;
    let mut sort_mode = SortMode::Pid;
    loop {
        let wait = next_refresh.saturating_duration_since(Instant::now());
        if event::poll(wait)? {
            match event::read()? {
                event::Event::Key(k) if k.code == KeyCode::Char('q') => {
                    break;
                }
                event::Event::Key(k) if k.code == KeyCode::Char('p') => sort_mode = SortMode::Pid,
                event::Event::Key(k) if k.code == KeyCode::Char('c') => sort_mode = SortMode::Cpu,
                event::Event::Key(k) if k.code == KeyCode::Char('m') => {
                    sort_mode = SortMode::Memory
                }
                _ => {}
            };
        }
        let now = Instant::now();
        if now >= next_refresh {
            let elapsed_seconds = now.duration_since(snapshot_time).as_secs_f64();
            snapshot_time = now;
            next_refresh = snapshot_time + interval;
            let snapshot_2: HashSet<Proc> = HashSet::from_iter(get_processes()?);
            handle_frame(
                term,
                ticks_per_second,
                &snapshot_1,
                &snapshot_2,
                elapsed_seconds,
                &sort_mode,
            )?;
            snapshot_1 = snapshot_2;
        }
    }
    Ok(())
}

fn handle_frame(
    term: &mut TerminalSession,
    ticks_per_second: f64,
    snapshot_1: &HashSet<Proc>,
    snapshot_2: &HashSet<Proc>,
    elapsed_seconds: f64,
    sort_mode: &SortMode,
) -> Result<(), Box<dyn Error>> {
    let target = snapshot_1.intersection(snapshot_2);
    let mut rows: Vec<(&Proc, f64)> = vec![];
    for proc in target {
        let p1 = snapshot_1.get(&proc).unwrap();
        let p2 = snapshot_2.get(&proc).unwrap();
        let delta_ticks = (p2.utime + p2.stime) - (p1.utime + p1.stime);
        let cpu_seconds = delta_ticks as f64 / ticks_per_second;
        let cpu_percent = 100.0 * cpu_seconds / elapsed_seconds;
        rows.push((p2, cpu_percent));
    }
    let max_rows = TerminalSession::max_rows()?;
    rows.sort_by(|a, b| match sort_mode {
        SortMode::Pid => a.0.pid.cmp(&b.0.pid),
        SortMode::Cpu => b.1.total_cmp(&a.1).then_with(|| a.0.pid.cmp(&b.0.pid)),
        SortMode::Memory => b.0.rss_kib.cmp(&a.0.rss_kib),
    });
    let visible_rows = &rows[..rows.len().min(max_rows)];

    term.clear()?;
    print_frame(&term.stdout, visible_rows)?;
    term.stdout.flush()?;
    Ok(())
}

fn print_frame(mut stdout: &Stdout, rows: &[(&Proc, f64)]) -> std::io::Result<()> {
    write!(
        stdout,
        "{:<10}{:<10}{:<20}{:<10}{:<20}{:>10}\r\n",
        "PID", "PPID", "STATE", "RSS_KiB", "NAME", "CPU%"
    )?;
    for (proc, cpu_percent) in rows {
        write!(stdout, "{}{:>10.1}\r\n", proc, cpu_percent)?;
    }
    Ok(())
}

fn get_processes() -> Result<Vec<Proc>, Box<dyn Error>> {
    let proc_dir = fs::read_dir("/proc")?;
    let mut processes: Vec<Proc> = vec![];
    for entry_res in proc_dir {
        let entry = match entry_res {
            Ok(proc) => proc,
            Err(_) => continue,
        };
        let f_name = entry.file_name().into_string().unwrap();
        let proc = match f_name.parse::<u32>() {
            Ok(proc) => proc,
            Err(_) => continue,
        };
        let status_contents = match read_status(proc) {
            Ok(contents) => contents,
            Err(_) => continue,
        };
        let stat_contents = match read_stat(proc) {
            Ok(contents) => contents,
            Err(_) => continue,
        };
        if let Ok(status_fields) = parse_status(&status_contents) {
            if let Ok(stat_fields) = parse_stat(&stat_contents) {
                if let Ok(proc) = Proc::from_map(&status_fields, &stat_fields) {
                    processes.push(proc);
                }
            }
        }
    }
    processes.sort_by_key(|p| p.pid);
    Ok(processes)
}

mod parser;
mod proc;
mod terminal;
#[cfg(test)]
mod tests;
