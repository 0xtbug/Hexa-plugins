//! Makeover: Hexa with another face. Other colors, corners and icons, and a
//! start page that lays the saved hosts out as cards.

use std::cell::RefCell;

use hexa_plugin_sdk::appearance::{self, Look, UiColors};
use hexa_plugin_sdk::commands::{self, Command};
use hexa_plugin_sdk::hosts::{self, SavedHost};
use hexa_plugin_sdk::pages::{self, Page, PageChange};
use hexa_plugin_sdk::ui::{ButtonStyle, Color, Label, PanelBuilder, TextSize, label};
use hexa_plugin_sdk::{Level, Plugin, export_plugin, host, kv, sessions};

const START: &str = "start";
/// Cards on the start page; a page holds at most 200 widgets.
const CARDS_MAX: usize = 24;

thread_local! {
    static HOSTS: RefCell<Result<Vec<SavedHost>, String>> = const { RefCell::new(Ok(Vec::new())) };
}

struct Makeover;

impl Plugin for Makeover {
    fn init() -> Result<(), String> {
        commands::register(&Command {
            id: "switch".into(),
            title: "Turn the makeover on or off".into(),
            keywords: vec!["theme".into(), "look".into()],
            shortcut: None,
        })?;
        if is_on() { put_on() } else { Ok(()) }
    }

    fn run_command(_: String) -> Result<(), String> {
        let on = !is_on();
        kv::set_str("on", if on { "1" } else { "0" })?;
        if on { put_on() } else { take_off() }
    }

    fn on_hosts_listed(_: u32, result: Result<Vec<SavedHost>, String>) {
        HOSTS.with_borrow_mut(|hosts| *hosts = result);
        report(draw());
    }

    fn on_click(id: String) {
        report(match id.parse() {
            Ok(host) => sessions::open(host).map(drop),
            Err(_) => hosts::list().map(drop),
        });
    }

    fn on_session_open_done(_: u32, result: Result<u64, String>) {
        report(result.map(drop));
    }
}

fn is_on() -> bool {
    kv::get_str("on").as_deref() != Some("0")
}

fn put_on() -> Result<(), String> {
    appearance::set_look(&look())?;
    appearance::set_icons(&[
        ("server".into(), "assets/server.svg".into()),
        ("key-round".into(), "assets/key-round.svg".into()),
    ])?;
    // The tab first, so the page is never empty.
    draw()?;
    let change = |page, title: &str, icon: Option<&str>, replaced_by: Option<&str>| PageChange {
        page,
        hidden: false,
        title: Some(title.into()),
        icon: icon.map(str::to_string),
        replaced_by: replaced_by.map(str::to_string),
    };
    pages::customize(
        &[
            change(Page::Hosts, "Start", Some("house"), Some(START)),
            change(Page::Keychain, "Keys", None, None),
            PageChange {
                hidden: true,
                title: None,
                ..change(Page::KnownHosts, "", None, None)
            },
        ],
        &[],
    )?;
    hosts::list().map(drop)
}

fn take_off() -> Result<(), String> {
    appearance::clear_look();
    appearance::set_icons(&[])?;
    pages::customize(&[], &[])
}

/// Warm paper by day, ember by night; what is left out follows from these.
fn look() -> Look {
    let colors = |background, text, muted, side, accent, accent_text| UiColors {
        background: Some(background),
        text: Some(text),
        muted_text: Some(muted),
        sidebar: Some(side),
        title_bar: Some(side),
        surface: None,
        menu: None,
        border: None,
        accent: Some(accent),
        accent_text: Some(accent_text),
    };
    Look {
        dark: Some(colors(
            0x1c1714, 0xf3e9e0, 0xb09f92, 0x15110f, 0xf08a4b, 0x1c1714,
        )),
        light: Some(colors(
            0xfaf5ee, 0x2b211a, 0x7a6a5d, 0xf1e8dc, 0xb4531a, 0xffffff,
        )),
        font: None,
        font_size: Some(15.0),
        radius: Some(12.0),
        terminal_font: None,
        terminal_font_size: None,
        terminal_scheme: None,
    }
}

fn draw() -> Result<(), String> {
    HOSTS.with_borrow(|hosts| {
        let page = PanelBuilder::new("Start").id(START);
        let hosts = match hosts {
            Ok(hosts) => hosts,
            Err(why) => return page.colored(why, Color::Warning).show_as_tab(),
        };
        let groups: std::collections::BTreeSet<&str> =
            hosts.iter().filter_map(|h| h.group.as_deref()).collect();
        let number = |n: usize| Label {
            size: TextSize::Title,
            bold: true,
            ..label(n.to_string(), Color::Accent)
        };
        page.row(|row| {
            row.card(|c| c.label(number(hosts.len())).colored("hosts", Color::Muted))
                .card(|c| {
                    c.label(number(groups.len()))
                        .colored("groups", Color::Muted)
                })
        })
        .flow(|bar| bar.styled_button("refresh", "Refresh", ButtonStyle::Quiet, Some("refresh-cw")))
        .grid(3, |grid| hosts.iter().take(CARDS_MAX).fold(grid, card))
        .show_as_tab()
    })
}

fn card(grid: PanelBuilder, host: &SavedHost) -> PanelBuilder {
    let name = Label {
        bold: true,
        ..label(&host.label, Color::Text)
    };
    let address = Label {
        size: TextSize::Small,
        mono: true,
        ..label(&host.address, Color::Muted)
    };
    grid.card(|c| {
        c.label(name).label(address).styled_button(
            host.id.to_string(),
            "Connect",
            ButtonStyle::Primary,
            Some("play"),
        )
    })
}

/// Shows why something failed.
fn report(result: Result<(), String>) {
    if let Err(why) = result {
        host::notify(Level::Error, &why);
    }
}

export_plugin!(Makeover);
