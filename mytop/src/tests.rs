use crate::parser::{parse_stat, parse_status};
use crate::proc::Proc;

#[test]
fn test_parse_file() {
    let status_fixture = String::from(
        "\
Name:   cat
Umask:  0002
State:  R (running)
Tgid:   49734
Ngid:   0
Pid:    49734
PPid:   49280
TracerPid:      0
Uid:    1000    1000    1000    1000
Gid:    1000    1000    1000    1000
FDSize: 256
Groups: 4 24 27 30 46 100 114 126 127 129 984 993 1000
NStgid: 49734
NSpid:  49734
NSpgid: 49734
NSsid:  49280
Kthread:        0
VmPeak:    17788 kB
VmSize:    17788 kB
VmLck:         0 kB
VmPin:         0 kB
VmHWM:      7476 kB
VmRSS:      7476 kB
\
    ",
    );
    let stat_fixture = String::from(
        "36681 ( cat) ) R 26785 36681 26785 34816 36681 4194304 495 0 0 0 \
    0 0 0 0 20 0 1 0 \
    155240 18214912 1871 18446744073709551615 104161838505984 104161843549165 \
    140735280527568 0 0 0 4 0 0 0 0 0 17 18 0 0 0 0 0 104161847822832 104161849311096 104162794205184 140735280534721 \
    140735280534741 140735280534741 140735280541675 0",
    );

    let status_fields = parse_status(&status_fixture).unwrap();
    let stat_fields = parse_stat(&stat_fixture).unwrap();
    let proc = Proc::from_map(&status_fields, &stat_fields).unwrap();
    assert_eq!(proc.name, "cat");
    assert_eq!(proc.state, "R (running)");
    assert_eq!(proc.rss_kib, Some(7476));
    assert_eq!(proc.pid, 49734);
    assert_eq!(proc.ppid, 49280);
    assert_eq!(proc.utime, 0);
    assert_eq!(proc.stime, 0);
    assert_eq!(proc.start_time, 155240);
}

#[test]
fn without_pid() {
    let fixture = String::from(
        "
Name:   cat
State:  R (running)
PPid:   49280
VmRSS:   7476 kB",
    );
    let stat_fixture = String::from(
        "36681 ( cat) ) R 26785 36681 26785 34816 36681 4194304 495 0 0 0 \
    0 0 0 0 20 0 1 0 \
    155240 18214912 1871 18446744073709551615 104161838505984 104161843549165 \
    140735280527568 0 0 0 4 0 0 0 0 0 17 18 0 0 0 0 0 104161847822832 104161849311096 104162794205184 140735280534721 \
    140735280534741 140735280534741 140735280541675 0",
    );
    let status = parse_status(&fixture);
    let stat = parse_stat(&stat_fixture);
    assert!(status.is_ok());
    assert!(stat.is_ok());
    let proc = Proc::from_map(&status.unwrap(), &stat.unwrap());
    assert!(proc.is_err());
}
