//! Own Terminal in a fake Hexa. Run `cargo hexa build` first.

use std::time::Duration;

use hexa_plugin_test::{Harness, wasm_path};

fn opened() -> (Harness, u64) {
    let mut h = Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build");
    h.run_command("open");
    h.advance(Duration::ZERO);
    let session = h.terminals()[0].0;
    (h, session)
}

#[test]
fn it_shows_back_a_line() {
    let (mut h, session) = opened();
    h.type_into_terminal(session, "hix\x7f\r");
    let text = h.terminal_text(session);
    assert!(text.contains("\r\nhi\r\n"), "{text:?}");
}

#[test]
fn exit_ends_it() {
    let (mut h, session) = opened();
    h.type_into_terminal(session, "exit\r");
    assert!(h.terminal_finished(session));
}
