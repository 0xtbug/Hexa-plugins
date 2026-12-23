//! Custom Page: a page of the plugin's own in the list at the left, with
//! the saved hosts counted by tag, and another accent color.

use std::collections::BTreeMap;

use hexa_plugin_sdk::appearance::{self, Look, UiColors};
use hexa_plugin_sdk::hosts::{self, SavedHost};
use hexa_plugin_sdk::pages::{self, NewPage};
use hexa_plugin_sdk::ui::{ButtonStyle, Color, PanelBuilder};
use hexa_plugin_sdk::{Plugin, export_plugin};

/// A page shows one of the plugin's tabs, by its id.
const TAB: &str = "tags";

struct CustomPage;

impl Plugin for CustomPage {
    fn init() -> Result<(), String> {
        // The tab first, so the page is never empty.
        page().text("Loading…").show_as_tab()?;
        let tags = NewPage {
            tab: TAB.into(),
            title: "Tags".into(),
            icon: "tag".into(),
        };
        pages::customize(&[], &[tags])?;
        appearance::set_look(&look())?;
        hosts::list().map(drop)
    }

    fn on_hosts_listed(_: u32, result: Result<Vec<SavedHost>, String>) {
        let _ = match result {
            Ok(hosts) => draw(&hosts),
            // Such as while the vault is locked.
            Err(why) => page().colored(why, Color::Warning).show_as_tab(),
        };
    }

    fn on_click(_: String) {
        let _ = hosts::list();
    }
}

fn page() -> PanelBuilder {
    PanelBuilder::new("Tags")
        .id(TAB)
        .flow(|bar| bar.styled_button("refresh", "Refresh", ButtonStyle::Quiet, Some("refresh-cw")))
}

fn draw(hosts: &[SavedHost]) -> Result<(), String> {
    let mut tags: BTreeMap<&str, usize> = BTreeMap::new();
    for tag in hosts.iter().flat_map(|h| &h.tags) {
        *tags.entry(tag).or_default() += 1;
    }
    page()
        .grid(3, |grid| {
            // A page holds at most 200 widgets and a card here is 4.
            tags.iter().take(40).fold(grid, |grid, (tag, count)| {
                grid.card(|c| c.text(*tag).stat("Hosts", count.to_string()))
            })
        })
        .show_as_tab()
}

/// Everything left out stays as the user has it.
fn look() -> Look {
    let accent = |color, text| UiColors {
        background: None,
        text: None,
        muted_text: None,
        sidebar: None,
        title_bar: None,
        surface: None,
        menu: None,
        border: None,
        accent: Some(color),
        accent_text: Some(text),
    };
    Look {
        dark: Some(accent(0x4fd1a5, 0x06281d)),
        light: Some(accent(0x0b7a55, 0xffffff)),
        font: None,
        font_size: None,
        radius: None,
        terminal_font: None,
        terminal_font_size: None,
        terminal_scheme: None,
    }
}

export_plugin!(CustomPage);
