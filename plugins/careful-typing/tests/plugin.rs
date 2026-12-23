//! Careful Typing in a fake Hexa. Run `cargo hexa build` first.

use std::time::Duration;

use hexa_plugin_test::{Harness, LineAnswer, ssh, wasm_path};

fn plugin() -> (Harness, u64) {
    let mut h = Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build");
    let web = ssh("web");
    let id = web.id;
    h.session_active(web);
    h.advance(Duration::ZERO);
    (h, id)
}

#[test]
fn a_dangerous_line_waits_for_a_yes() {
    let (mut h, web) = plugin();
    assert_eq!(h.enter_line(web, "ls -la"), Some(LineAnswer::Send));
    assert_eq!(h.enter_line(web, "rm -rf /srv"), Some(LineAnswer::Hold));
    h.answer_confirm(false);
    assert_eq!(h.line_answer(), Some(LineAnswer::Drop));
    assert_eq!(h.enter_line(web, "rm -rf /srv"), Some(LineAnswer::Hold));
    h.answer_confirm(true);
    assert_eq!(h.line_answer(), Some(LineAnswer::Send));
}

#[test]
fn earlier_commands_complete_the_line() {
    let (mut h, web) = plugin();
    h.enter_line(web, "journalctl -fu nginx");
    h.type_line(web, "jour");
    assert_eq!(h.suggestion(web).as_deref(), Some("nalctl -fu nginx"));
    h.type_line(web, "x");
    assert_eq!(h.suggestion(web), None);
    assert_eq!(h.stored()["history"], b"journalctl -fu nginx");
}
