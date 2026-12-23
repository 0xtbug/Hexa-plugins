//! Reads the output of the one command System Monitor runs on a server.

/// One reading of a Linux server. Byte counts are bytes; the CPU and network
/// numbers are counters since boot, so a rate needs two samples.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sample {
    /// All CPU time, in jiffies.
    pub cpu_total: u64,
    /// Idle and I/O wait time, in jiffies.
    pub cpu_idle: u64,
    pub cores: u32,
    /// `MemTotal - MemAvailable`, what the kernel can't give back.
    pub mem_used: u64,
    pub mem_total: u64,
    pub swap_used: u64,
    pub swap_total: u64,
    /// Bytes received and sent over every interface but `lo`.
    pub rx: u64,
    pub tx: u64,
    /// Of `/`; both 0 when `df` printed nothing.
    pub disk_used: u64,
    pub disk_total: u64,
    pub uptime_secs: u64,
    /// Load average over 1, 5 and 15 minutes.
    pub load: (f32, f32, f32),
}

fn number(field: Option<&str>) -> u64 {
    field.and_then(|f| f.parse().ok()).unwrap_or(0)
}

/// Reads the output of `cat /proc/stat /proc/meminfo /proc/net/dev
/// /proc/uptime /proc/loadavg; df -kP /`. Anything without the CPU, memory
/// and uptime lines is an error: the server isn't Linux.
pub fn parse(output: &str) -> Result<Sample, String> {
    let mut s = Sample::default();
    let (mut cpu, mut mem_total, mut mem_available, mut uptime) = (false, None, None, false);
    let (mut swap_total, mut swap_free) = (0, 0);
    for line in output.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let Some(&first) = fields.first() else {
            continue;
        };
        if first == "cpu" {
            let values: Vec<u64> = fields[1..].iter().map(|f| number(Some(f))).collect();
            // user nice system idle iowait irq softirq steal; guest time is
            // already counted in user.
            s.cpu_total = values.iter().take(8).sum();
            s.cpu_idle = values.get(3).copied().unwrap_or(0) + values.get(4).copied().unwrap_or(0);
            cpu = values.len() >= 4;
        } else if first.starts_with("cpu") && first[3..].bytes().all(|b| b.is_ascii_digit()) {
            s.cores += 1;
        } else if let Some(key) = first.strip_suffix(':').filter(|_| fields.len() == 3) {
            let kb = number(fields.get(1).copied()) * 1024;
            match key {
                "MemTotal" => mem_total = Some(kb),
                "MemAvailable" => mem_available = Some(kb),
                "SwapTotal" => swap_total = kb,
                "SwapFree" => swap_free = kb,
                _ => {}
            }
        } else if let Some((name, rest)) = line.split_once(':') {
            // /proc/net/dev: "  eth0: rx_bytes ... (8 receive) tx_bytes ...".
            let counters: Vec<&str> = rest.split_whitespace().collect();
            if counters.len() >= 16 && name.trim() != "lo" {
                s.rx += number(counters.first().copied());
                s.tx += number(counters.get(8).copied());
            }
        } else if fields.len() == 2 && fields.iter().all(|f| f.parse::<f64>().is_ok()) {
            uptime = true;
            s.uptime_secs = fields[0].parse::<f64>().unwrap_or(0.0) as u64;
        } else if fields.len() == 5 && fields[3].contains('/') {
            let avg = |i: usize| fields[i].parse::<f32>().unwrap_or(0.0);
            s.load = (avg(0), avg(1), avg(2));
        } else if fields.len() == 6 && fields[5] == "/" {
            s.disk_total = number(fields.get(1).copied()) * 1024;
            s.disk_used = number(fields.get(2).copied()) * 1024;
        }
    }
    let (Some(total), Some(available)) = (mem_total, mem_available) else {
        return Err("no memory figures: is this a Linux server?".to_string());
    };
    if !cpu || !uptime {
        return Err("no CPU or uptime figures: is this a Linux server?".to_string());
    }
    s.mem_total = total;
    s.mem_used = total.saturating_sub(available);
    s.swap_total = swap_total;
    s.swap_used = swap_total.saturating_sub(swap_free);
    s.cores = s.cores.max(1);
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ubuntu_proc() {
        let s = parse(include_str!("../tests/fixtures/proc-ubuntu.txt")).unwrap();
        assert_eq!(s.cpu_total, 1_299_968);
        assert_eq!(s.cpu_idle, 1_293_904);
        assert_eq!(s.cores, 2);
        assert_eq!(s.mem_total, 8_040_380 * 1024);
        assert_eq!(s.mem_used, (8_040_380 - 4_836_192) * 1024);
        assert_eq!(s.swap_total, 2_097_148 * 1024);
        assert_eq!(s.swap_used, (2_097_148 - 1_835_004) * 1024);
        assert_eq!(s.rx, 1_073_741_824, "lo is left out");
        assert_eq!(s.tx, 268_435_456);
        assert_eq!(s.disk_total, 51_290_592 * 1024);
        assert_eq!(s.disk_used, 21_474_836 * 1024);
        assert_eq!(s.uptime_secs, 106_731);
        assert_eq!(s.load, (0.42, 0.35, 0.30));
    }

    #[test]
    fn garbage_is_an_error() {
        assert!(parse("").is_err());
        assert!(parse("Darwin mac-mini 23.1.0\n").is_err());
        // A cpu line alone is not enough.
        assert!(parse("cpu  1 2 3 4 5 6 7 8 0 0\n").is_err());
    }
}
