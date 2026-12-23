//! Widget Gallery in a fake Hexa. Run `cargo hexa build` first.

use hexa_plugin_test::{Harness, wasm_path};

fn gallery() -> Harness {
    let mut h = Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build");
    h.run_command("open");
    h
}

/// The tab as text, to look for words in.
fn shown(h: &Harness) -> String {
    format!("{:?}", h.tab("gallery").expect("the tab"))
}

#[test]
fn the_command_opens_the_tab() {
    let h = gallery();
    assert_eq!(h.open_tabs(), ["gallery"]);
    assert!(shown(&h).contains("Nothing yet."));
}

#[test]
fn it_says_what_happened() {
    let mut h = gallery();
    h.click("deploy");
    assert!(shown(&h).contains("Clicked deploy."));
    h.input("region", "sg");
    assert!(shown(&h).contains("region is now"));
    h.toggle("alerts", false);
    assert!(shown(&h).contains("alerts is off."));
}

#[test]
fn a_password_is_never_shown() {
    let mut h = gallery();
    h.input("password", "hunter2");
    assert!(!shown(&h).contains("hunter2"));
}
