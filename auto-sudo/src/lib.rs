//! Auto Sudo: when an SSH session shows `[sudo] password for <you>:`, asks
//! Hexa to type the session's saved login password. The plugin never sees
//! the password; Hexa checks the prompt again before typing.

mod prompt;

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use hexa_plugin_sdk::sessions::{self, Kind, Session};
use hexa_plugin_sdk::ui::{self, PanelBuilder};
use hexa_plugin_sdk::{Level, Plugin, export_plugin, host, kv, terminal};

use prompt::{is_retry, is_sudo_prompt};

/// The `kv` key for the on/off switch; missing means on.
const ENABLED_KEY: &str = "enabled";

/// One watched session.
#[derive(Default)]
struct Watched {
    label: String,
    /// The text after the last newline it printed.
    last_line: String,
    /// The password was asked for at the prompt now on screen.
    sent: bool,
    /// sudo refused the password: wait until output without a prompt.
    stopped: bool,
    filled: u32,
}

struct State {
    enabled: bool,
    sessions: BTreeMap<u64, Watched>,
    /// `send-password` requests waiting for an answer, by session.
    pending: HashMap<u32, u64>,
    last_error: Option<String>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        enabled: true,
        sessions: BTreeMap::new(),
        pending: HashMap::new(),
        last_error: None,
    });
}

fn show(state: &State) {
    let status = if state.enabled {
        "Auto Sudo: on"
    } else {
        "Auto Sudo: off"
    };
    let mut panel = PanelBuilder::new("Auto Sudo").toggle(ENABLED_KEY, "Enabled", state.enabled);
    for watched in state.sessions.values() {
        panel = panel.stat(watched.label.clone(), format!("{} filled", watched.filled));
    }
    if let Some(err) = &state.last_error {
        panel = panel.text(format!("Last error: {err}"));
    }
    if let Err(err) = ui::status(0, status, None).and_then(|()| panel.show()) {
        host::log(Level::Warning, &err);
    }
}

fn watch(session: &Session) {
    if session.kind != Kind::Ssh {
        return;
    }
    let new = STATE.with(|state| {
        let state = &mut *state.borrow_mut();
        if state.sessions.contains_key(&session.id) {
            return false;
        }
        state.sessions.insert(
            session.id,
            Watched {
                label: session.label.clone(),
                ..Watched::default()
            },
        );
        true
    });
    if new && let Err(err) = terminal::watch(session.id) {
        host::log(Level::Warning, &err);
    }
}

struct AutoSudo;

impl Plugin for AutoSudo {
    fn init() -> Result<(), String> {
        STATE.with(|state| {
            state.borrow_mut().enabled = kv::get_str(ENABLED_KEY).as_deref() != Some("false");
        });
        for session in sessions::all() {
            watch(&session);
        }
        STATE.with(|state| show(&state.borrow()));
        Ok(())
    }

    fn on_session_opened(session: Session) {
        watch(&session);
        STATE.with(|state| show(&state.borrow()));
    }

    fn on_session_activated(session: Option<Session>) {
        if let Some(session) = session {
            watch(&session);
            STATE.with(|state| show(&state.borrow()));
        }
    }

    fn on_session_closed(id: u64) {
        STATE.with(|state| {
            let state = &mut *state.borrow_mut();
            state.sessions.remove(&id);
            show(state);
        });
    }

    fn on_watch_done(_request: u32, result: Result<(), String>) {
        if let Err(err) = result {
            STATE.with(|state| {
                let state = &mut *state.borrow_mut();
                state.last_error = Some(err);
                show(state);
            });
        }
    }

    fn on_terminal_output(session: u64, text: String) {
        STATE.with(|state| {
            let state = &mut *state.borrow_mut();
            let enabled = state.enabled;
            let Some(watched) = state.sessions.get_mut(&session) else {
                return;
            };
            match text.rfind('\n') {
                Some(at) => watched.last_line = text[at + 1..].to_string(),
                None => watched.last_line.push_str(&text),
            }
            let at_prompt = is_sudo_prompt(&watched.last_line);
            if is_retry(&text) {
                watched.stopped = true;
            } else if !at_prompt && !text.trim().is_empty() {
                // sudo got past the prompt, or the user typed: start over.
                watched.stopped = false;
            }
            if !at_prompt {
                watched.sent = false;
                return;
            }
            if !enabled || watched.sent || watched.stopped {
                return;
            }
            watched.sent = true;
            match terminal::send_password(session) {
                Ok(request) => {
                    state.pending.insert(request, session);
                }
                Err(err) => {
                    state.last_error = Some(err);
                    show(state);
                }
            }
        });
    }

    fn on_password_sent(request: u32, result: Result<(), String>) {
        STATE.with(|state| {
            let state = &mut *state.borrow_mut();
            let session = state.pending.remove(&request);
            match result {
                Ok(()) => {
                    if let Some(watched) = session.and_then(|s| state.sessions.get_mut(&s)) {
                        watched.filled += 1;
                    }
                }
                Err(err) => state.last_error = Some(err),
            }
            show(state);
        });
    }

    fn on_toggle(id: String, on: bool) {
        if id != ENABLED_KEY {
            return;
        }
        STATE.with(|state| {
            let state = &mut *state.borrow_mut();
            state.enabled = on;
            if let Err(err) = kv::set_str(ENABLED_KEY, if on { "true" } else { "false" }) {
                host::log(Level::Warning, &err);
            }
            show(state);
        });
    }
}

export_plugin!(AutoSudo);
