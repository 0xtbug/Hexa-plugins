//! System Monitor: CPU, memory, network, disk and uptime of the server on
//! the active tab, or of this PC, in the status bar and a panel. This file
//! wires Hexa's events to `monitor.rs`, which holds the logic.

mod format;
mod monitor;
mod proc;

use std::cell::RefCell;

use hexa_plugin_sdk::requests::Pending;
use hexa_plugin_sdk::sessions::Kind;
use hexa_plugin_sdk::{Level, Plugin, export_plugin, host, local, remote, sessions, timers, ui};

use monitor::{COMMAND, INTERVAL_MS, LocalReading, Monitor, Source};

/// How long the command may take on a slow server.
const TIMEOUT_MS: u32 = 5_000;

#[derive(Default)]
struct State {
    monitor: Monitor,
    /// Commands still running, by the session they run on.
    asked: Pending<u64>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn show(monitor: &Monitor) {
    let shown = ui::status(0, &monitor.status(), Some(&monitor.tooltip()))
        .and_then(|()| monitor.panel().show());
    if let Err(err) = shown {
        host::log(Level::Warning, &err);
    }
}

/// The active tab's source: its server when it is a connected SSH session,
/// this PC otherwise.
fn active_source() -> Source {
    match sessions::active() {
        Some(s) if s.kind == Kind::Ssh && s.connected => Source::Server {
            session: s.id,
            label: s.label,
        },
        _ => Source::Local,
    }
}

fn local_reading(usage: local::Usage) -> LocalReading {
    // The disk mounted at "/" or, on Windows and macOS, the biggest one.
    let disk = usage
        .disks
        .iter()
        .find(|d| d.mount == "/")
        .or_else(|| usage.disks.iter().max_by_key(|d| d.total))
        .map(|d| (d.used, d.total));
    LocalReading {
        cpu_percent: usage.cpu_percent,
        cores: usage.cores,
        mem_used: usage.mem_used,
        mem_total: usage.mem_total,
        swap_used: usage.swap_used,
        swap_total: usage.swap_total,
        rx_total: usage.net_rx_total,
        tx_total: usage.net_tx_total,
        disk,
        uptime_secs: usage.uptime_secs,
    }
}

fn sample() {
    STATE.with(|state| {
        let state = &mut *state.borrow_mut();
        let source = active_source();
        state.monitor.set_source(source.clone());
        match source {
            Source::Server { session, .. } => {
                // One command at a time per plugin; a slow server skips a beat.
                if !state.asked.is_empty() {
                    return;
                }
                match remote::exec(session, COMMAND, TIMEOUT_MS) {
                    Ok(request) => state.asked.insert(request, session),
                    Err(err) => {
                        state.monitor.unavailable(err);
                        show(&state.monitor);
                    }
                }
            }
            Source::Local => {
                match local::stats() {
                    Ok(usage) => state.monitor.add_local(local_reading(usage)),
                    Err(err) => state.monitor.unavailable(err),
                }
                show(&state.monitor);
            }
        }
    });
}

/// Why a command's output has no numbers: the server's own complaint when
/// it printed one, else what the parser missed.
fn reason(output: &remote::Output, parse_error: String) -> String {
    String::from_utf8_lossy(&output.stderr)
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map_or(parse_error, str::to_string)
}

struct SystemMonitor;

impl Plugin for SystemMonitor {
    fn init() -> Result<(), String> {
        timers::set_interval(INTERVAL_MS);
        Ok(())
    }

    fn on_timer(_id: u32) {
        sample();
    }

    fn on_exec_done(request: u32, result: Result<remote::Output, String>) {
        STATE.with(|state| {
            let state = &mut *state.borrow_mut();
            let Some(session) = state.asked.take(request) else {
                return;
            };
            // The user moved to another tab while it ran.
            if !matches!(state.monitor.source(), Some(Source::Server { session: s, .. }) if *s == session)
            {
                return;
            }
            match result {
                Ok(output) => match proc::parse(&String::from_utf8_lossy(&output.stdout)) {
                    Ok(sample) => state.monitor.add_sample(sample),
                    Err(err) => state.monitor.unavailable(reason(&output, err)),
                },
                Err(err) => state.monitor.unavailable(err),
            }
            show(&state.monitor);
        });
    }
}

export_plugin!(SystemMonitor);
