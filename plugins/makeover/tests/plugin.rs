//! Makeover in a fake Hexa. Run `cargo hexa build` first.

use std::time::Duration;

use hexa_plugin_test::{Harness, Page, SavedHostInfo, wasm_path};

fn plugin() -> Harness {
    let mut h = Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build");
    h.saved_hosts(vec![SavedHostInfo {
        id: 1,
        label: "web".into(),
        address: "10.0.0.1".into(),
        port: 22,
        username: None,
        group: Some("prod".into()),
        tags: Vec::new(),
    }]);
    h
}

#[test]
fn the_start_page_replaces_the_hosts() {
    let mut h = plugin();
    h.advance(Duration::ZERO);
    let pages = h.pages();
    assert_eq!(pages.changes[0].page, Page::Hosts);
    assert_eq!(pages.changes[0].replaced_by.as_deref(), Some("start"));
    assert!(pages.changes[2].hidden);
    // The hosts came after the first drawing.
    h.click("refresh");
    h.advance(Duration::ZERO);
    let tab = format!("{:?}", h.tab("start").unwrap());
    assert!(tab.contains("web") && tab.contains("10.0.0.1"), "{tab}");
    h.click("1");
    h.advance(Duration::ZERO);
    assert_eq!(h.open_sessions()[0].label, "web");
}

#[test]
fn the_command_takes_everything_off_and_on() {
    let mut h = plugin();
    assert!(h.look().is_some());
    assert_eq!(h.icons().len(), 2);
    h.run_command("switch");
    assert!(h.look().is_none());
    assert!(h.icons().is_empty() && h.pages().changes.is_empty());
    h.run_command("switch");
    assert!(h.look().is_some());
}
