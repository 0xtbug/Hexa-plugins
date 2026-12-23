//! What System Monitor knows: where its numbers come from, the last two
//! minutes of readings, and what the status bar and panel show.

use std::collections::VecDeque;

use hexa_plugin_sdk::ui::PanelBuilder;

use crate::format::{self, View};
use crate::proc::Sample;

/// How many readings the charts keep: two minutes at one every 2 seconds.
pub const HISTORY: usize = 60;
/// How often it reads.
pub const INTERVAL_MS: u32 = 2_000;
/// The one command it runs on a server.
pub const COMMAND: &str =
    "cat /proc/stat /proc/meminfo /proc/net/dev /proc/uptime /proc/loadavg; df -kP /";

/// Where the numbers come from.
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    Server { session: u64, label: String },
    Local,
}

impl Source {
    pub fn label(&self) -> &str {
        match self {
            Source::Server { label, .. } => label,
            Source::Local => "this PC",
        }
    }
}

/// This PC's numbers, as Hexa gives them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LocalReading {
    pub cpu_percent: f32,
    pub cores: u32,
    pub mem_used: u64,
    pub mem_total: u64,
    pub swap_used: u64,
    pub swap_total: u64,
    /// Bytes since boot.
    pub rx_total: u64,
    pub tx_total: u64,
    /// Used and total bytes of the main disk.
    pub disk: Option<(u64, u64)>,
    pub uptime_secs: u64,
}

/// One reading, the same shape for a server and this PC.
#[derive(Clone, Debug, Default, PartialEq)]
struct Reading {
    /// `None` until there are two samples to compare.
    cpu_percent: Option<f32>,
    cores: u32,
    mem_used: u64,
    mem_total: u64,
    swap_used: u64,
    swap_total: u64,
    disk: Option<(u64, u64)>,
    uptime_secs: u64,
    /// Only servers report it.
    load: Option<(f32, f32, f32)>,
    rx_per_sec: Option<u64>,
    tx_per_sec: Option<u64>,
}

#[derive(Debug, Default)]
pub struct Monitor {
    source: Option<Source>,
    last_sample: Option<Sample>,
    last_net: Option<(u64, u64)>,
    history: VecDeque<Reading>,
    /// Why the source has no numbers, such as a server that isn't Linux.
    problem: Option<String>,
}

fn fraction(used: u64, total: u64) -> f32 {
    if total == 0 {
        0.0
    } else {
        (used as f64 / total as f64).clamp(0.0, 1.0) as f32
    }
}

impl Monitor {
    pub fn source(&self) -> Option<&Source> {
        self.source.as_ref()
    }

    /// Moves to `source`; a different one starts over, so the charts never
    /// mix two machines.
    pub fn set_source(&mut self, source: Source) {
        if self.source.as_ref() != Some(&source) {
            *self = Monitor {
                source: Some(source),
                ..Monitor::default()
            };
        }
    }

    pub fn add_sample(&mut self, sample: Sample) {
        let secs = INTERVAL_MS as f32 / 1000.0;
        let rates = self
            .last_sample
            .as_ref()
            .map(|prev| format::rates(prev, &sample, secs));
        self.push(Reading {
            cpu_percent: rates.map(|r| r.cpu_percent),
            cores: sample.cores,
            mem_used: sample.mem_used,
            mem_total: sample.mem_total,
            swap_used: sample.swap_used,
            swap_total: sample.swap_total,
            disk: (sample.disk_total > 0).then_some((sample.disk_used, sample.disk_total)),
            uptime_secs: sample.uptime_secs,
            load: Some(sample.load),
            rx_per_sec: rates.map(|r| r.rx_per_sec),
            tx_per_sec: rates.map(|r| r.tx_per_sec),
        });
        self.last_sample = Some(sample);
    }

    pub fn add_local(&mut self, local: LocalReading) {
        let secs = INTERVAL_MS as u64 / 1000;
        let per_sec = |prev: u64, now: u64| now.saturating_sub(prev) / secs;
        let net = self
            .last_net
            .map(|(rx, tx)| (per_sec(rx, local.rx_total), per_sec(tx, local.tx_total)));
        self.push(Reading {
            cpu_percent: Some(local.cpu_percent),
            cores: local.cores,
            mem_used: local.mem_used,
            mem_total: local.mem_total,
            swap_used: local.swap_used,
            swap_total: local.swap_total,
            disk: local.disk,
            uptime_secs: local.uptime_secs,
            load: None,
            rx_per_sec: net.map(|n| n.0),
            tx_per_sec: net.map(|n| n.1),
        });
        self.last_net = Some((local.rx_total, local.tx_total));
    }

    fn push(&mut self, reading: Reading) {
        self.problem = None;
        self.history.push_back(reading);
        while self.history.len() > HISTORY {
            self.history.pop_front();
        }
    }

    /// The source has no numbers; it shows `reason` and nothing else.
    pub fn unavailable(&mut self, reason: impl Into<String>) {
        self.problem = Some(reason.into());
        self.history.clear();
        self.last_sample = None;
        self.last_net = None;
    }

    fn label(&self) -> &str {
        self.source.as_ref().map_or("", Source::label)
    }

    pub fn status(&self) -> String {
        if self.problem.is_some() {
            return format!("not available on {}", self.label());
        }
        match self.history.back() {
            Some(r) => format::status(&View {
                cpu_percent: r.cpu_percent,
                mem_used: r.mem_used,
                mem_total: r.mem_total,
                rx_per_sec: r.rx_per_sec,
                tx_per_sec: r.tx_per_sec,
            }),
            None => format!("reading {}…", self.label()),
        }
    }

    pub fn tooltip(&self) -> String {
        format!("System Monitor: {}", self.label())
    }

    pub fn panel(&self) -> PanelBuilder {
        let panel = PanelBuilder::new("System Monitor").heading(self.label());
        if let Some(problem) = &self.problem {
            return panel.text(format!("Not available on {}: {problem}", self.label()));
        }
        let Some(now) = self.history.back() else {
            return panel.text("Reading…");
        };
        let mut panel = panel;
        if let Some(cpu) = now.cpu_percent {
            let cores = if now.cores == 1 { "core" } else { "cores" };
            panel = panel.bar(
                "CPU",
                format!("{cpu:.0}% of {} {cores}", now.cores),
                cpu / 100.0,
            );
        }
        panel = panel.bar(
            "Memory",
            format::pair(now.mem_used, now.mem_total),
            fraction(now.mem_used, now.mem_total),
        );
        if let Some((used, total)) = now.disk {
            panel = panel.bar("Disk", format::pair(used, total), fraction(used, total));
        }
        if now.swap_total > 0 {
            panel = panel.stat("Swap", format::pair(now.swap_used, now.swap_total));
        }
        panel = panel.stat("Uptime", format::uptime(now.uptime_secs));
        if let Some((one, five, fifteen)) = now.load {
            panel = panel.stat("Load", format!("{one:.2} {five:.2} {fifteen:.2}"));
        }
        let points = |f: fn(&Reading) -> Option<f32>| -> Vec<f32> {
            self.history.iter().filter_map(f).collect()
        };
        let rate =
            |n: Option<u64>| n.map_or_else(String::new, |n| format!(" {}/s", format::bytes(n)));
        panel
            .separator()
            .chart(
                format!(
                    "CPU{}",
                    now.cpu_percent
                        .map_or_else(String::new, |c| format!(" {c:.0}%"))
                ),
                &points(|r| r.cpu_percent),
            )
            .chart(
                format!("Download{}", rate(now.rx_per_sec)),
                &points(|r| r.rx_per_sec.map(|n| n as f32)),
            )
            .chart(
                format!("Upload{}", rate(now.tx_per_sec)),
                &points(|r| r.tx_per_sec.map(|n| n as f32)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::proc::parse;

    fn server(label: &str) -> Source {
        Source::Server {
            session: 1,
            label: label.to_string(),
        }
    }

    #[test]
    fn keeps_two_minutes() {
        let mut m = Monitor::default();
        m.set_source(Source::Local);
        for _ in 0..HISTORY + 5 {
            m.add_local(LocalReading::default());
        }
        assert_eq!(m.history.len(), HISTORY);
    }

    #[test]
    fn a_new_source_starts_over() {
        let mut m = Monitor::default();
        m.set_source(server("web-1"));
        m.add_sample(parse(include_str!("../tests/fixtures/proc-ubuntu.txt")).unwrap());
        m.set_source(server("web-1"));
        assert_eq!(m.history.len(), 1, "same source keeps its history");
        m.set_source(server("web-2"));
        assert!(m.history.is_empty() && m.last_sample.is_none());
        assert_eq!(m.status(), "reading web-2…");
    }

    #[test]
    fn a_problem_hides_every_number() {
        let mut m = Monitor::default();
        m.set_source(server("mac"));
        m.add_sample(parse(include_str!("../tests/fixtures/proc-ubuntu.txt")).unwrap());
        m.unavailable("not Linux");
        assert_eq!(m.status(), "not available on mac");
        assert!(m.history.is_empty());
    }
}
