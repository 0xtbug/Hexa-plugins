//! Proxmox Import: adds a Proxmox cluster's VMs and containers as hosts,
//! either from an SSH session to one of its nodes (`script.rs`), into a
//! group "Proxmox: <session>" reached through that node, or from the
//! Proxmox API with a token (`api.rs`), into "Proxmox: <address>", synced
//! again every few minutes. `parse.rs` reads what Proxmox answers.

mod api;
mod parse;
mod script;

use std::cell::RefCell;
use std::collections::VecDeque;

use hexa_plugin_sdk::requests::Pending;
use hexa_plugin_sdk::sessions::{self, Kind, Session};
use hexa_plugin_sdk::ui::PanelBuilder;
use hexa_plugin_sdk::{
    Level, Plugin, export_plugin, host, hosts, http, kv, remote, storage, timers,
};

/// pvesh is slow on big clusters: one call per running guest.
const TIMEOUT_MS: u32 = 30_000;
/// Where the API settings are kept.
const API_KEY: &str = "api";
/// Requests Hexa lets a plugin have in flight.
const IN_FLIGHT: usize = 4;
/// The schedule ticks once a minute.
const MINUTE_MS: u32 = 60_000;

/// What an API request was for.
enum Asked {
    Resources,
    /// The interfaces of `guests[ix]`.
    Interfaces(usize),
}

/// An API sync in progress.
struct ApiRun {
    config: api::Config,
    guests: Vec<parse::Guest>,
    /// Running guests whose addresses are still to be asked for.
    queue: VecDeque<usize>,
    asked: Pending<Asked>,
}

/// What the user typed in the API form, until it is saved.
struct Form {
    address: String,
    token: String,
    secret: String,
    minutes: String,
    error: Option<String>,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            address: String::new(),
            token: String::new(),
            secret: String::new(),
            minutes: "15".into(),
            error: None,
        }
    }
}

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
    /// The saved API settings; `None` until saved, or while the vault is
    /// locked.
    api: Option<api::Config>,
    form: Form,
    api_run: Option<ApiRun>,
    /// The API sync waiting for Hexa's answer.
    api_syncing: Option<u32>,
    api_result: Option<String>,
    api_skipped: Vec<(String, String)>,
    /// Minutes since the last API sync started.
    idle_minutes: u32,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

fn ssh_session() -> Option<Session> {
    sessions::active().filter(|s| s.kind == Kind::Ssh && s.connected)
}

fn show(state: &State) {
    let mut panel = PanelBuilder::new("Proxmox Import").heading("Over SSH");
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
        panel = panel.text(result.clone());
    }
    panel = skipped(panel, &state.skipped);
    panel = show_api(panel.separator().heading("Proxmox API"), state);
    if let Err(err) = panel.show() {
        host::log(Level::Warning, &err);
    }
}

fn skipped(mut panel: PanelBuilder, list: &[(String, String)]) -> PanelBuilder {
    if !list.is_empty() {
        panel = panel.heading("Skipped");
        for (name, reason) in list {
            panel = panel.text(format!("{name}: {reason}"));
        }
    }
    panel
}

fn show_api(mut panel: PanelBuilder, state: &State) -> PanelBuilder {
    match &state.api {
        Some(c) => {
            panel = panel.text(if c.minutes > 0 {
                format!("Syncs {} every {} minutes.", c.address, c.minutes)
            } else {
                format!("Syncs {} when you ask.", c.address)
            });
            panel = if state.api_run.is_some() || state.api_syncing.is_some() {
                panel.text("Syncing…")
            } else {
                panel.button("api-sync", "Sync now")
            };
            panel = panel.button("api-forget", "Forget these settings");
        }
        None => {
            let form = &state.form;
            panel = panel
                .text("Or sync from the Proxmox API with a token, without an SSH session. Hexa asks you once to allow the server.")
                .input("api-address", "Address, such as 192.168.1.10 or pve.lan:8006", form.address.clone())
                .input("api-token", "API token ID (user@realm!name)", form.token.clone())
                // The secret is never sent back to the panel.
                .input("api-secret", "Token secret", "")
                .input("api-minutes", "Sync every (minutes, 0 = only when asked)", form.minutes.clone());
            if let Some(error) = &form.error {
                panel = panel.text(error.clone());
            }
            panel = panel.button("api-save", "Save and sync");
        }
    }
    if let Some(result) = &state.api_result {
        panel = panel.text(result.clone());
    }
    skipped(panel, &state.api_skipped)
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

/// Reads the saved API settings, once the vault lets it.
fn load(state: &mut State) {
    if state.api.is_none() {
        state.api = kv::get_str(API_KEY).and_then(|text| api::Config::from_json(&text));
    }
}

fn get(c: &api::Config, url: String) -> Result<u32, String> {
    http::fetch(&http::Request {
        method: "GET".into(),
        url,
        headers: vec![
            api::auth_header(c),
            ("Accept".into(), "application/json".into()),
        ],
        body: Vec::new(),
    })
}

fn start_api(state: &mut State) {
    let Some(config) = state.api.clone() else {
        return;
    };
    if state.api_run.is_some() || state.api_syncing.is_some() {
        return;
    }
    state.idle_minutes = 0;
    match get(&config, api::resources_url(&config)) {
        Ok(request) => {
            let mut asked = Pending::default();
            asked.insert(request, Asked::Resources);
            state.api_run = Some(ApiRun {
                config,
                guests: Vec::new(),
                queue: VecDeque::new(),
                asked,
            });
        }
        Err(err) => fail_api(state, err),
    }
}

fn fail_api(state: &mut State, why: String) {
    state.api_run = None;
    state.api_result = Some(format!("Sync failed: {why}"));
}

/// Asks for more addresses while there is room, and syncs once all are in.
fn pump(state: &mut State, mut run: ApiRun) {
    while run.asked.len() < IN_FLIGHT {
        let Some(ix) = run.queue.pop_front() else {
            break;
        };
        // A guest whose request can't be sent just has no address.
        if let Ok(request) = get(
            &run.config,
            api::interfaces_url(&run.config, &run.guests[ix]),
        ) {
            run.asked.insert(request, Asked::Interfaces(ix));
        }
    }
    if !run.asked.is_empty() {
        state.api_run = Some(run);
        return;
    }
    let (entries, skipped) = parse::entries(&run.guests);
    state.api_skipped = skipped;
    let group = format!("Proxmox: {}", run.config.address);
    match hosts::sync(&group, None, &entries) {
        Ok(request) => state.api_syncing = Some(request),
        Err(err) => fail_api(state, err),
    }
}

fn api_answer(state: &mut State, request: u32, result: Result<http::Response, String>) {
    let Some(mut run) = state.api_run.take() else {
        return;
    };
    let Some(asked) = run.asked.take(request) else {
        state.api_run = Some(run);
        return;
    };
    match asked {
        Asked::Resources => {
            let body = match result {
                Ok(r) if r.status == 200 => r.body,
                Ok(r) => return fail_api(state, api::status_error(r.status)),
                Err(err) => return fail_api(state, err),
            };
            match api::guests_from_api(&String::from_utf8_lossy(&body)) {
                Ok(guests) => {
                    run.queue = (0..guests.len())
                        .filter(|ix| guests[*ix].status == "running")
                        .collect();
                    run.guests = guests;
                }
                Err(err) => return fail_api(state, err),
            }
        }
        Asked::Interfaces(ix) => {
            // No agent, or no permission for it: the guest is listed as
            // having no address.
            if let Ok(r) = result
                && r.status == 200
            {
                run.guests[ix].address = api::address_from_api(&String::from_utf8_lossy(&r.body));
            }
        }
    }
    pump(state, run);
}

struct ProxmoxImport;

impl Plugin for ProxmoxImport {
    fn init() -> Result<(), String> {
        timers::set_interval(MINUTE_MS);
        update(|state| {
            load(state);
            start_api(state);
        });
        Ok(())
    }

    fn on_timer(_id: u32) {
        update(|state| {
            load(state);
            let Some(minutes) = state.api.as_ref().map(|c| c.minutes) else {
                return;
            };
            state.idle_minutes = state.idle_minutes.saturating_add(1);
            if minutes > 0 && state.idle_minutes >= minutes {
                start_api(state);
            }
        });
    }

    fn on_session_activated(_session: Option<Session>) {
        update(|_| {});
    }

    fn on_input(id: String, value: String) {
        // No redraw: the field keeps what the user types.
        STATE.with(|state| {
            let form = &mut state.borrow_mut().form;
            match id.as_str() {
                "api-address" => form.address = value,
                "api-token" => form.token = value,
                "api-secret" => form.secret = value,
                "api-minutes" => form.minutes = value,
                _ => {}
            }
        });
    }

    fn on_click(id: String) {
        update(|state| match id.as_str() {
            "import" => import(state),
            "api-save" => {
                let form = &state.form;
                let saved =
                    api::Config::new(&form.address, &form.token, &form.secret, &form.minutes)
                        .and_then(|c| kv::set_str(API_KEY, &c.to_json()).map(|()| c));
                match saved {
                    Ok(config) => {
                        state.api = Some(config);
                        state.form = Form::default();
                        state.api_result = None;
                        start_api(state);
                    }
                    Err(err) => state.form.error = Some(err),
                }
            }
            "api-sync" => start_api(state),
            "api-forget" => {
                storage::remove(API_KEY);
                state.api = None;
                state.api_run = None;
                state.api_result = None;
                state.api_skipped.clear();
            }
            _ => {}
        });
    }

    fn on_http_done(request: u32, result: Result<http::Response, String>) {
        update(|state| api_answer(state, request, result));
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
            let summary = |s: hosts::Summary| {
                format!(
                    "{} added, {} updated, {} removed",
                    s.added, s.updated, s.removed
                )
            };
            if state.syncing == Some(request) {
                state.syncing = None;
                match result {
                    Ok(s) => state.result = Some(summary(s)),
                    Err(err) => fail(state, err),
                }
            } else if state.api_syncing == Some(request) {
                state.api_syncing = None;
                match result {
                    Ok(s) => state.api_result = Some(summary(s)),
                    Err(err) => fail_api(state, err),
                }
            }
        });
    }
}

/// Runs the import script on the active SSH session.
fn import(state: &mut State) {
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
}

export_plugin!(ProxmoxImport);
