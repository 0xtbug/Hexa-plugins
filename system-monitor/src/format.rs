//! Numbers as people read them, and the status bar text.

use crate::proc::Sample;

/// What changed between two samples, per second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rates {
    pub cpu_percent: f32,
    pub rx_per_sec: u64,
    pub tx_per_sec: u64,
}

/// Rates between two samples `secs` apart. Counters that went back, as
/// after a reboot, count as no change.
pub fn rates(prev: &Sample, now: &Sample, secs: f32) -> Rates {
    let total = now.cpu_total.saturating_sub(prev.cpu_total);
    let idle = now.cpu_idle.saturating_sub(prev.cpu_idle).min(total);
    let cpu_percent = if total == 0 || now.cpu_total < prev.cpu_total {
        0.0
    } else {
        ((total - idle) as f64 * 100.0 / total as f64) as f32
    };
    let per_sec = |a: u64, b: u64| (b.saturating_sub(a) as f64 / f64::from(secs.max(0.001))) as u64;
    Rates {
        cpu_percent,
        rx_per_sec: per_sec(prev.rx, now.rx),
        tx_per_sec: per_sec(prev.tx, now.tx),
    }
}

const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];

/// The unit `n` reads best in, and the size of that unit.
fn unit(n: u64) -> (usize, f64) {
    let mut i = 0;
    let mut size = 1.0;
    while i + 1 < UNITS.len() && n as f64 >= size * 1024.0 {
        i += 1;
        size *= 1024.0;
    }
    (i, size)
}

/// One decimal under 10, none from 10 up.
fn amount(value: f64) -> String {
    if value < 10.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.0}")
    }
}

/// `512 B`, `20 KB`, `1.2 MB`, `3.1 GB` (powers of 1024).
pub fn bytes(n: u64) -> String {
    let (i, size) = unit(n);
    if i == 0 {
        format!("{n} B")
    } else {
        format!("{} {}", amount(n as f64 / size), UNITS[i])
    }
}

/// `3.1/7.7 GB`: both in the unit that suits `total`.
pub fn pair(used: u64, total: u64) -> String {
    let (i, size) = unit(total);
    if i == 0 {
        return format!("{used}/{total} B");
    }
    format!(
        "{}/{} {}",
        amount(used as f64 / size),
        amount(total as f64 / size),
        UNITS[i]
    )
}

/// `1d 5h 38m`, `1h 1m`, `0m`.
pub fn uptime(secs: u64) -> String {
    let (days, hours, minutes) = (secs / 86_400, secs / 3_600 % 24, secs / 60 % 60);
    match (days, hours) {
        (0, 0) => format!("{minutes}m"),
        (0, _) => format!("{hours}h {minutes}m"),
        _ => format!("{days}d {hours}h {minutes}m"),
    }
}

/// What the status bar shows. A number not known yet (the first sample has
/// no rates) is left out.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    pub cpu_percent: Option<f32>,
    pub mem_used: u64,
    pub mem_total: u64,
    pub rx_per_sec: Option<u64>,
    pub tx_per_sec: Option<u64>,
}

/// `CPU 12% · RAM 3.1/8 GB · ↑ 20 KB/s ↓ 1.2 MB/s`.
pub fn status(view: &View) -> String {
    let mut parts = Vec::new();
    if let Some(cpu) = view.cpu_percent {
        parts.push(format!("CPU {cpu:.0}%"));
    }
    parts.push(format!("RAM {}", pair(view.mem_used, view.mem_total)));
    if let (Some(rx), Some(tx)) = (view.rx_per_sec, view.tx_per_sec) {
        parts.push(format!("↑ {}/s ↓ {}/s", bytes(tx), bytes(rx)));
    }
    parts.join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proc::parse;

    #[test]
    fn rates_from_two_samples() {
        let a = parse(include_str!("../tests/fixtures/proc-ubuntu.txt")).unwrap();
        let b = parse(include_str!("../tests/fixtures/proc-ubuntu-2.txt")).unwrap();
        let r = rates(&a, &b, 2.0);
        assert_eq!(r.cpu_percent, 12.0);
        assert_eq!(r.rx_per_sec, 1_258_291);
        assert_eq!(r.tx_per_sec, 20_480);
        // Counters that went back (a reboot) give zero, not a huge rate.
        let r = rates(&b, &a, 2.0);
        assert_eq!((r.cpu_percent, r.rx_per_sec, r.tx_per_sec), (0.0, 0, 0));
    }

    #[test]
    fn bytes_formatting() {
        assert_eq!(bytes(512), "512 B");
        assert_eq!(bytes(20_480), "20 KB");
        assert_eq!(bytes(1_258_291), "1.2 MB");
        assert_eq!(bytes(3_328_599_654), "3.1 GB");
        assert_eq!(pair(3_281_088_512, 8_233_349_120), "3.1/7.7 GB");
        assert_eq!(pair(4 << 30, 16 << 30), "4.0/16 GB");
    }

    #[test]
    fn uptime_formatting() {
        assert_eq!(uptime(106_731), "1d 5h 38m");
        assert_eq!(uptime(3_700), "1h 1m");
        assert_eq!(uptime(59), "0m");
    }

    #[test]
    fn status_text() {
        let mut view = View {
            cpu_percent: Some(12.0),
            mem_used: 3_281_088_512,
            mem_total: 8_233_349_120,
            rx_per_sec: Some(1_258_291),
            tx_per_sec: Some(20_480),
        };
        assert_eq!(
            status(&view),
            "CPU 12% · RAM 3.1/7.7 GB · ↑ 20 KB/s ↓ 1.2 MB/s"
        );
        view.cpu_percent = None;
        view.rx_per_sec = None;
        view.tx_per_sec = None;
        assert_eq!(status(&view), "RAM 3.1/7.7 GB");
    }
}
