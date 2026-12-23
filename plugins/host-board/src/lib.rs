//! Host Board: the saved hosts as a table in a tab of its own. Also
//! stars hosts from their menu, opens a second session from a tab's, and
//! marks errors in terminals.

mod board;

use std::cell::RefCell;

use board::Entry;
use hexa_plugin_sdk::commands::{self, Command};
use hexa_plugin_sdk::hosts::{self, HostChange, SavedHost};
use hexa_plugin_sdk::terminal::{self, Highlight, HighlightColor};
use hexa_plugin_sdk::ui::{self, MenuPick, MenuPlace, PanelBuilder, menu_item, table_row};
use hexa_plugin_sdk::{Level, Plugin, export_plugin, host, kv, sessions};

const TAB: &str = "board";
/// The dropdown's choice for every group; a group can't be named this,
/// since Hexa trims names.
const ALL: &str = " ";

#[derive(Default)]
struct State {
    hosts: Vec<Entry>,
    search: String,
    group: String,
    /// The host to star once the list is here.
    star: Option<u64>,
    /// Why there is no list, such as a locked vault.
    problem: Option<String>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

struct HostBoard;

impl Plugin for HostBoard {
    fn init() -> Result<(), String> {
        commands::register(&Command {
            id: "open".into(),
            title: "Open the host board".into(),
            keywords: vec!["servers".into(), "table".into()],
            shortcut: None,
        })?;
        ui::set_menu(&[
            menu_item(MenuPlace::Toolbar, "open", "Hosts"),
            menu_item(MenuPlace::Host, "star", "Star or unstar"),
            menu_item(MenuPlace::Tab, "again", "Open another session"),
        ])?;
        mark_errors(marks_on())
    }

    fn run_command(_: String) -> Result<(), String> {
        open_board()
    }

    fn on_menu_picked(pick: MenuPick) {
        let done = match (pick.id.as_str(), pick.host) {
            ("open", _) => open_board(),
            ("star", Some(id)) => {
                STATE.with_borrow_mut(|s| s.star = Some(id));
                hosts::list().map(drop)
            }
            ("again", Some(id)) => sessions::open(id).map(drop),
            ("again", None) => Err("This session has no saved host.".into()),
            _ => Ok(()),
        };
        report(done);
    }

    fn on_hosts_listed(_: u32, result: Result<Vec<SavedHost>, String>) {
        let star = STATE.with_borrow_mut(|s| {
            match result {
                Ok(list) => {
                    s.hosts = list.into_iter().map(entry).collect();
                    s.problem = None;
                }
                Err(why) => s.problem = Some(why),
            }
            let id = s.star.take()?;
            s.hosts.iter().find(|h| h.id == id).cloned()
        });
        if let Some(host) = star {
            let change = HostChange {
                label: None,
                address: None,
                port: None,
                username: None,
                group: None,
                tags: Some(host.toggled()),
            };
            report(hosts::update(host.id, &change).map(drop));
        }
        report(draw());
    }

    fn on_host_edited(_: u32, result: Result<u64, String>) {
        report(result.and_then(|_| hosts::list()).map(drop));
    }

    fn on_session_open_done(_: u32, result: Result<u64, String>) {
        report(result.map(drop));
    }

    fn on_input(id: String, value: String) {
        STATE.with_borrow_mut(|s| match id.as_str() {
            "search" => s.search = value,
            "group" => s.group = value.trim().to_string(),
            _ => {}
        });
        report(draw());
    }

    fn on_toggle(_: String, on: bool) {
        report(kv::set_str("marks", if on { "1" } else { "0" }));
        report(mark_errors(on));
        report(draw());
    }

    fn on_click(id: String) {
        match id.parse() {
            Ok(host) => report(sessions::open(host).map(drop)),
            Err(_) => report(hosts::list().map(drop)),
        }
    }
}

fn open_board() -> Result<(), String> {
    draw()?;
    ui::open_tab(TAB)?;
    hosts::list().map(drop)
}

fn draw() -> Result<(), String> {
    STATE.with_borrow(|s| {
        let mut choices = vec![(ALL, "All groups")];
        choices.extend(
            board::groups(&s.hosts)
                .into_iter()
                .take(199)
                .map(|g| (g, g)),
        );
        let group = if s.group.is_empty() { ALL } else { &s.group };
        let found = board::shown(&s.hosts, &s.search, &s.group);
        let count = format!(
            "{} of {} hosts. Click one to open it.",
            found.len(),
            s.hosts.len()
        );
        let rows = found
            .iter()
            .take(500)
            .map(|h| {
                let name = if h.starred() {
                    format!("★ {}", h.label)
                } else {
                    h.label.clone()
                };
                table_row(h.id.to_string(), &[&name, &h.address, &h.group])
            })
            .collect();
        PanelBuilder::new("Hosts")
            .id(TAB)
            .input("search", "Search", &s.search)
            .select("group", "Group", &choices, Some(group))
            .text(s.problem.clone().unwrap_or(count))
            .table(&["Name", "Address", "Group"], rows)
            .toggle("marks", "Mark errors and warnings in terminals", marks_on())
            .button("refresh", "Refresh")
            .show_as_tab()
    })
}

fn marks_on() -> bool {
    kv::get_str("marks").as_deref() != Some("0")
}

fn mark_errors(on: bool) -> Result<(), String> {
    let rule = |pattern: &str, color| Highlight {
        pattern: pattern.into(),
        color,
        bold: true,
        underline: false,
    };
    let rules = [
        rule(r"(?i)\b(error|failed|fatal)\b", HighlightColor::Red),
        rule(r"(?i)\bwarn(ing)?\b", HighlightColor::Yellow),
    ];
    terminal::set_highlights(if on { &rules } else { &[] })
}

fn entry(host: SavedHost) -> Entry {
    Entry {
        id: host.id,
        label: host.label,
        address: host.address,
        group: host.group.unwrap_or_default(),
        tags: host.tags,
    }
}

/// Shows why something failed.
fn report(result: Result<(), String>) {
    if let Err(why) = result {
        host::notify(Level::Error, &why);
    }
}

export_plugin!(HostBoard);
