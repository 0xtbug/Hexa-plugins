//! Server Uptime against a fake server. Run `cargo hexa build` first.

use std::time::Duration;

use hexa_plugin_test::{Harness, local_shell, ssh, wasm_path};

fn plugin() -> Harness {
    let mut h = Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build");
    h.on_exec("cat /proc/uptime", "7500.00 100.00\n");
    h
}

#[test]
fn shows_the_uptime_of_the_server_in_front() {
    let mut h = plugin();
    h.session_active(ssh("web-1"));
    h.advance(Duration::ZERO); // the answer arrives
    assert_eq!(h.status_text(0).as_deref(), Some("up 2 h 5 min"));

    h.session_active(local_shell());
    assert_eq!(h.status_text(0), None);
}

#[test]
fn asks_again_every_30_seconds() {
    let mut h = plugin();
    h.session_active(ssh("web-1"));
    h.advance(Duration::from_secs(61));
    assert_eq!(h.execs().len(), 3);
}

#[test]
fn shows_nothing_when_the_user_says_no() {
    let mut h = plugin();
    h.approve_hosts(false);
    h.session_active(ssh("web-1"));
    h.advance(Duration::ZERO);
    assert_eq!(h.status_text(0), None);
}
