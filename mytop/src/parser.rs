use crate::proc::Proc;
use std::collections::HashMap;
use std::error::Error;
use std::fs;
use std::path::Path;

pub fn read_status(pid: u32) -> Result<String, std::io::Error> {
    let p = format!("/proc/{}/status", pid);
    let path = Path::new(&p);
    fs::read_to_string(path)
}

pub fn read_stat(pid: u32) -> Result<String, std::io::Error> {
    let p = format!("/proc/{}/stat", pid);
    let path = Path::new(&p);
    fs::read_to_string(path)
}

pub fn parse_status(contents: &str) -> Result<HashMap<String, String>, Box<dyn Error>> {
    let mut map: HashMap<String, String> = HashMap::new();
    for line in contents.lines() {
        if let Some((key, value)) = line.split_once(":") {
            match key {
                "Pid" | "PPid" | "State" | "VmRSS" | "Name" => {
                    map.insert(key.trim().to_string(), value.trim().to_string());
                }
                _ => continue,
            }
        }
    }
    Ok(map)
}

pub fn parse_stat(contents: &str) -> Result<HashMap<String, u64>, Box<dyn Error>> {
    let mut map: HashMap<String, u64> = HashMap::new();
    let idx = contents.rfind(')').ok_or("unable read name")? + 1;
    let trimmed = &contents[idx..];
    let metrics: Vec<&str> = trimmed.split_whitespace().collect();
    map.insert(
        String::from("utime"),
        metrics.get(11).ok_or("unable read utime")?.parse()?,
    );
    map.insert(
        String::from("stime"),
        metrics.get(12).ok_or("unable read stime")?.parse()?,
    );
    map.insert(
        String::from("starttime"),
        metrics.get(19).ok_or("unable read starttime")?.parse()?,
    );
    Ok(map)
}
