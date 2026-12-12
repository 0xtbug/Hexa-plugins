//! Proxmox Import: from an SSH session to a Proxmox node, adds the
//! cluster's VMs and containers as hosts in a group "Proxmox: <session>",
//! reached through that node. `parse.rs` reads what the node prints.

mod parse;
mod script;

use std::cell::RefCell;

use hexa_plugin_sdk::sessions::{self, Kind, Session};
use hexa_plugin_sdk::ui::PanelBuilder;
use hexa_plugin_sdk::{Level, Plugin, export_plugin, host, hosts, remote};

/// pvesh is slow on big clusters: one call per running guest.
const TIMEOUT_MS: u32 = 30_000;

#[derive(Default)]
struct State {
    /// The import command running: request id, session and its label.
    running: Option<(u32, u64, String)>,
    /// The sync waiting for Hexa's answer.
    syncing: Option<u32>,
    /// What the last import did, or why it failed.
    result: Option<String>,
    /// Guests left out of the last import, with the reason.
    skipped: Vec<(String, String)>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn ssh_session() -> Option<Session> {
    sessions::active().filter(|s| s.kind == Kind::Ssh && s.connected)
}

fn show(state: &State) {
    let mut panel = PanelBuilder::new("Proxmox Import");
    panel = match (ssh_session(), &state.running) {
        (_, Some((_, _, label))) => panel.text(format!("Importing from {label}…")),
        (Some(session), None) => panel
            .text(format!(
                "Guests of the cluster {} belongs to.",
                session.label
            ))
            .button("import", "Import from this server"),
        (None, None) => panel.text("Open an SSH session to a Proxmox node to import its guests."),
    };
    if let Some(result) = &state.result {
        panel = panel.separator().text(result.clone());
    }
    if !state.skipped.is_empty() {
        panel = panel.heading("Skipped");
        for (name, reason) in &state.skipped {
            panel = panel.text(format!("{name}: {reason}"));
        }
    }
    if let Err(err) = panel.show() {
        host::log(Level::Warning, &err);
    }
}

fn update(f: impl FnOnce(&mut State)) {
    STATE.with(|state| {
        let state = &mut *state.borrow_mut();
        f(state);
        show(state);
    });
}

fn fail(state: &mut State, why: String) {
    state.result = Some(format!("Import failed: {why}"));
}

struct ProxmoxImport;

impl Plugin for ProxmoxImport {
    fn init() -> Result<(), String> {
        update(|_| {});
        Ok(())
    }

    fn on_session_activated(_session: Option<Session>) {
        update(|_| {});
    }

    fn on_click(id: String) {
        if id != "import" {
            return;
        }
        update(|state| {
            if state.running.is_some() || state.syncing.is_some() {
                return;
            }
            let Some(session) = ssh_session() else {
                return;
            };
            match remote::exec(session.id, &script::command(), TIMEOUT_MS) {
                Ok(request) => state.running = Some((request, session.id, session.label)),
                Err(err) => fail(state, err),
            }
        });
    }

    fn on_exec_done(request: u32, result: Result<remote::Output, String>) {
        update(|state| {
            let Some((_, session, label)) = state.running.take_if(|(r, _, _)| *r == request) else {
                return;
            };
            let output = match result {
                Ok(output) => output,
                Err(err) => return fail(state, err),
            };
            if output.exit_code != Some(0) {
                let stderr = String::from_utf8_lossy(&output.stderr);
                let why = stderr
                    .lines()
                    .find(|l| !l.trim().is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("exit code {:?}", output.exit_code));
                return fail(state, why);
            }
            let guests = match parse::parse(&String::from_utf8_lossy(&output.stdout)) {
                Ok(guests) => guests,
                Err(err) => return fail(state, err),
            };
            let (entries, skipped) = parse::entries(&guests);
            state.skipped = skipped;
            match hosts::sync(&format!("Proxmox: {label}"), Some(session), &entries) {
                Ok(request) => state.syncing = Some(request),
                Err(err) => fail(state, err),
            }
        });
    }

    fn on_synced(request: u32, result: Result<hosts::Summary, String>) {
        update(|state| {
            if state.syncing != Some(request) {
                return;
            }
            state.syncing = None;
            match result {
                Ok(s) => {
                    state.result = Some(format!(
                        "{} added, {} updated, {} removed",
                        s.added, s.updated, s.removed
                    ));
                }
                Err(err) => fail(state, err),
            }
        });
    }
}

export_plugin!(ProxmoxImport);
