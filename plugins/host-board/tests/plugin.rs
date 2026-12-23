//! Host Board in a fake Hexa. Run `cargo hexa build` first.

use std::time::Duration;

use hexa_plugin_test::{Harness, MenuPlace, Panel, SavedHostInfo, Widget, wasm_path};

fn host(id: u64, label: &str, group: Option<&str>) -> SavedHostInfo {
    SavedHostInfo {
        id,
        label: label.into(),
        address: format!("10.0.0.{id}"),
        port: 22,
        username: None,
        group: group.map(str::to_string),
        tags: Vec::new(),
    }
}

fn plugin() -> Harness {
    let mut h = Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build");
    h.saved_hosts(vec![host(1, "web", Some("prod")), host(2, "db", None)]);
    h
}

/// The board's rows, as the names in them.
fn names(tab: &Panel) -> Vec<String> {
    let rows = tab.widgets.iter().find_map(|w| match w {
        Widget::Table { rows, .. } => Some(rows),
        _ => None,
    });
    let rows = rows.expect("a table");
    rows.iter().map(|r| r.cells[0].clone()).collect()
}

#[test]
fn the_button_opens_a_board_that_searches() {
    let mut h = plugin();
    h.pick_menu("open", MenuPlace::Toolbar, None, None);
    assert_eq!(h.open_tabs(), ["board"]);
    h.advance(Duration::ZERO);
    assert_eq!(names(&h.tab("board").unwrap()), ["db", "web"]);
    h.input("search", "WE");
    assert_eq!(names(&h.tab("board").unwrap()), ["web"]);
    h.input("search", "");
    h.input("group", "prod");
    assert_eq!(names(&h.tab("board").unwrap()), ["web"]);
    h.input("group", " ");
    assert_eq!(names(&h.tab("board").unwrap()), ["db", "web"]);
}

#[test]
fn a_click_opens_a_session() {
    let mut h = plugin();
    h.click("1");
    h.advance(Duration::ZERO);
    assert_eq!(h.open_sessions()[0].label, "web");
    h.approve_hosts(false);
    h.click("2");
    h.advance(Duration::ZERO);
    assert!(h.notifications()[0].1.contains("denied"));
}

#[test]
fn starring_changes_the_host_and_moves_it_up() {
    let mut h = plugin();
    h.run_command("open");
    h.pick_menu("star", MenuPlace::Host, Some(1), None);
    for _ in 0..4 {
        h.advance(Duration::ZERO);
    }
    assert_eq!(h.hosts()[0].tags, ["starred"]);
    assert_eq!(names(&h.tab("board").unwrap()), ["★ web", "db"]);
}

#[test]
fn marks_turn_off_and_stay_off() {
    let mut h = plugin();
    assert_eq!(h.highlights().len(), 2);
    h.toggle("marks", false);
    assert!(h.highlights().is_empty());
    assert_eq!(h.stored()["marks"], b"0");
}
