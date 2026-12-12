use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::hash::{Hash, Hasher};

#[derive(Clone)]
pub(crate) struct Proc {
    pub(crate) name: String,
    pub(crate) pid: u32,
    pub(crate) ppid: u32,
    pub(crate) state: String,
    pub(crate) rss_kib: Option<u64>,
    pub(crate) utime: u64,
    pub(crate) stime: u64,
    pub(crate) start_time: u64,
}

impl Proc {
    pub(crate) fn from_map(
        status_fields: &HashMap<String, String>,
        stat_fields: &HashMap<String, u64>,
    ) -> Result<Proc, Box<dyn Error>> {
        let name = status_fields
            .get("Name")
            .ok_or("missing Name field")?
            .to_owned();
        let pid: u32 = status_fields
            .get("Pid")
            .ok_or("missing Pid field")?
            .parse()?;
        let ppid: u32 = status_fields
            .get("PPid")
            .ok_or("missing PPid field")?
            .parse()?;
        let state = status_fields
            .get("State")
            .ok_or("missing State field")?
            .to_owned();
        let rss_kib = match status_fields.get("VmRSS") {
            None => None,
            Some(text) => {
                let value = text.split_whitespace().next().ok_or("empty VmRSS value")?;
                Some(value.parse::<u64>()?)
            }
        };

        let utime = stat_fields.get("utime").unwrap().to_owned();
        let stime = stat_fields.get("stime").unwrap().to_owned();
        let start_time = stat_fields.get("starttime").unwrap().to_owned();

        Ok(Proc {
            name,
            pid,
            ppid,
            state,
            rss_kib,
            utime,
            stime,
            start_time,
        })
    }
}

impl Display for Proc {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let rss = self
            .rss_kib
            .map(|value| value.to_string())
            .unwrap_or_else(|| "-".to_owned());
        write!(
            f,
            "{:<10}{:<10}{:<20}{:<10}{:<20.20}",
            self.pid, self.ppid, self.state, rss, self.name
        )
    }
}

impl PartialEq for Proc {
    fn eq(&self, other: &Self) -> bool {
        self.pid == other.pid && self.start_time == other.start_time
    }
}

impl Eq for Proc {}

impl Hash for Proc {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (self.start_time, self.pid as u64).hash(state)
    }
}
