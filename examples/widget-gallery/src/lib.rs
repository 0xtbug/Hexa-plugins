//! Widget Gallery: every widget in one tab, and a line at the top that says
//! what was clicked, typed or switched last.

use std::cell::RefCell;

use hexa_plugin_sdk::commands::{self, Command};
use hexa_plugin_sdk::ui::{self, ButtonStyle, Color, PanelBuilder, row, table_row};
use hexa_plugin_sdk::{Plugin, export_plugin};

/// The tab's id.
const TAB: &str = "gallery";

thread_local! {
    static LAST: RefCell<String> = RefCell::new("Nothing yet.".into());
}

struct Gallery;

impl Plugin for Gallery {
    fn init() -> Result<(), String> {
        commands::register(&Command {
            id: "open".into(),
            title: "Open the widget gallery".into(),
            keywords: vec!["ui".into()],
            shortcut: None,
        })
    }

    fn run_command(_: String) -> Result<(), String> {
        draw()?;
        ui::open_tab(TAB)
    }

    // Buttons, rows and table rows all arrive here with their id.
    fn on_click(id: String) {
        happened(format!("Clicked {id}."));
    }

    // Fields and dropdowns: the new text, or the id of the choice.
    fn on_input(id: String, value: String) {
        // A password field sends what was typed; never show or log it.
        happened(match id.as_str() {
            "password" => "Typed a password.".into(),
            _ => format!("{id} is now {value:?}."),
        });
    }

    fn on_toggle(id: String, on: bool) {
        happened(format!("{id} is {}.", if on { "on" } else { "off" }));
    }
}

/// Remembers what happened and draws the tab again. Setting a tab replaces
/// all its widgets, so there is no other state to keep in step.
fn happened(what: String) {
    LAST.replace(what);
    let _ = draw();
}

fn draw() -> Result<(), String> {
    PanelBuilder::new("Widget gallery")
        .id(TAB)
        .colored(LAST.with_borrow(String::clone), Color::Accent)
        .row(|r| r.column(values).column(fields))
        .separator()
        .row(|r| r.column(lists).column(layouts))
        .show_as_tab()
}

fn values(c: PanelBuilder) -> PanelBuilder {
    c.heading("Values")
        .text("Plain text.")
        .stat("Uptime", "3 days")
        .bar("CPU", "42%", 0.42)
        .meter("Disk", "91%", 0.91, Color::Danger)
        .chart("Network", &[1., 4., 2., 8., 5., 7., 3.])
        .markdown("**Markdown** with `code` and [a link](https://github.com/0xtbug/Hexa).")
}

fn fields(c: PanelBuilder) -> PanelBuilder {
    c.heading("Fields")
        .input("name", "Name", "web-1")
        .password("password", "Password")
        .text_area("notes", "Notes", "Several\nlines")
        .select(
            "region",
            "Region",
            &[("sg", "Singapore"), ("jkt", "Jakarta")],
            Some("jkt"),
        )
        .toggle("alerts", "Alerts", true)
}

fn lists(c: PanelBuilder) -> PanelBuilder {
    let mut backup = row("backup", "Backup");
    backup.detail = Some("Ran at 02:00".into());
    backup.trailing = Some("4.2 GB".into());
    c.heading("Lists")
        .rows(vec![backup, row("deploy", "Deploy")])
        .table(
            &["Name", "Port"],
            vec![
                table_row("nginx", &["nginx", "443"]),
                // No id: this one can't be clicked.
                table_row("", &["postgres", "5432"]),
            ],
        )
}

fn layouts(c: PanelBuilder) -> PanelBuilder {
    c.heading("Buttons and layout")
        .button("plain", "Plain")
        .flow(|f| {
            f.styled_button("start", "Start", ButtonStyle::Primary, Some("play"))
                .styled_button("remove", "Remove", ButtonStyle::Danger, Some("trash"))
                .styled_button("refresh", "Refresh", ButtonStyle::Quiet, Some("refresh-cw"))
        })
        .grid(3, |g| {
            ["One", "Two", "Three"]
                .into_iter()
                .fold(g, |g, name| g.card(|c| c.text(name)))
        })
}

export_plugin!(Gallery);
