//! Server Uptime: runs a command on the server in front every 30 seconds
//! and shows the answer in the status bar.

use std::cell::{Cell, RefCell};

use hexa_plugin_sdk::remote::{self, Output};
use hexa_plugin_sdk::requests::Pending;
use hexa_plugin_sdk::sessions::{self, Kind, Session};
use hexa_plugin_sdk::{Plugin, export_plugin, timers, ui};

thread_local! {
    /// The SSH session in front.
    static SESSION: Cell<Option<u64>> = const { Cell::new(None) };
    /// Which session each request was for, so an answer that comes after
    /// the user switched tabs isn't shown for the wrong server.
    static ASKED: RefCell<Pending<u64>> = RefCell::default();
}

struct Uptime;

impl Plugin for Uptime {
    fn init() -> Result<(), String> {
        timers::set_interval(30_000);
        show(sessions::active());
        Ok(())
    }

    fn on_session_activated(session: Option<Session>) {
        show(session);
    }

    fn on_timer(_: u32) {
        ask();
    }

    fn on_exec_done(request: u32, result: Result<Output, String>) {
        let asked = ASKED.with_borrow_mut(|a| a.take(request));
        if asked.is_none() || asked != SESSION.get() {
            return;
        }
        let text = match result {
            Ok(output) => uptime(&String::from_utf8_lossy(&output.stdout)),
            // Such as when the user said no.
            Err(_) => None,
        };
        let _ = match text {
            Some(text) => ui::status(0, &text, Some("Time since the server started")),
            None => ui::clear_status(0),
        };
    }
}

fn show(session: Option<Session>) {
    let ssh = session.filter(|s| s.kind == Kind::Ssh && s.connected);
    SESSION.set(ssh.map(|s| s.id));
    let _ = ui::clear_status(0);
    ask();
}

fn ask() {
    let Some(session) = SESSION.get() else { return };
    // The first call on a server makes Hexa ask the user.
    if let Ok(request) = remote::exec(session, "cat /proc/uptime", 5_000) {
        ASKED.with_borrow_mut(|a| a.insert(request, session));
    }
}

/// `/proc/uptime` holds seconds since boot, then idle seconds.
fn uptime(text: &str) -> Option<String> {
    let seconds: f64 = text.split_whitespace().next()?.parse().ok()?;
    let minutes = seconds as u64 / 60;
    Some(match (minutes / 1440, minutes / 60 % 24) {
        (0, 0) => format!("up {minutes} min"),
        (0, hours) => format!("up {hours} h {} min", minutes % 60),
        (days, hours) => format!("up {days} d {hours} h"),
    })
}

#[cfg(test)]
mod tests {
    use super::uptime;

    #[test]
    fn uptime_is_short() {
        assert_eq!(uptime("150.2 9.1").as_deref(), Some("up 2 min"));
        assert_eq!(uptime("7500 9").as_deref(), Some("up 2 h 5 min"));
        assert_eq!(uptime("200000 9").as_deref(), Some("up 2 d 7 h"));
        assert_eq!(uptime("not linux"), None);
    }
}

export_plugin!(Uptime);
