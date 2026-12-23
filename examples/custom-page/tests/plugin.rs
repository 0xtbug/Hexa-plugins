//! Custom Page in a fake Hexa. Run `cargo hexa build` first.

use std::time::Duration;

use hexa_plugin_test::{Harness, SavedHostInfo, wasm_path};

fn host(id: u64, tags: &[&str]) -> SavedHostInfo {
    SavedHostInfo {
        id,
        label: format!("web-{id}"),
        address: "10.0.0.1".into(),
        port: 22,
        username: None,
        group: None,
        tags: tags.iter().map(|t| t.to_string()).collect(),
    }
}

#[test]
fn counts_hosts_by_tag() {
    let mut h = Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build");
    h.saved_hosts(vec![host(1, &["prod", "db"]), host(2, &["prod"])]);
    h.click("refresh");
    h.advance(Duration::ZERO);
    let shown = format!("{:?}", h.tab("tags").expect("the page"));
    assert!(shown.contains("prod") && shown.contains("db"), "{shown}");
    assert!(shown.contains("\"2\""), "{shown}");
}

#[test]
fn adds_a_page_and_a_look() {
    let h = Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build");
    assert!(format!("{:?}", h.pages()).contains("Tags"));
    assert!(h.look().is_some());
}
