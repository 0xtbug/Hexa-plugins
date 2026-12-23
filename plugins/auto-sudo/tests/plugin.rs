//! Auto Sudo in a fake Hexa. Run `cargo hexa build` first.

use std::time::Duration;

use hexa_plugin_test::{Harness, Widget, ssh, wasm_path};

const PROMPT: &str = "[sudo] password for budi: ";

/// The plugin with one SSH session in front, logged in as budi with a
/// saved password.
fn plugin() -> (Harness, u64) {
    let mut h = Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build");
    let web = ssh("web-1");
    let id = web.id;
    h.set_login(id, "budi", true);
    h.session_active(web);
    h.advance(Duration::ZERO);
    (h, id)
}

/// The session prints `text`, and Hexa's answers come back.
fn prints(h: &mut Harness, session: u64, text: &str) {
    let line = text.rsplit('\n').next().unwrap_or(text);
    h.set_cursor_line(session, line);
    h.terminal_output(session, text);
    h.advance(Duration::ZERO);
    h.advance(Duration::ZERO);
}

fn panel_texts(h: &Harness) -> Vec<String> {
    let panel = h.panel().expect("a panel");
    panel
        .widgets
        .iter()
        .filter_map(|w| match w {
            Widget::Text(text) => Some(text.clone()),
            Widget::Stat { label, value } => Some(format!("{label}: {value}")),
            _ => None,
        })
        .collect()
}

#[test]
fn fills_sudo_prompt() {
    let (mut h, web) = plugin();
    assert_eq!(h.status_text(0).as_deref(), Some("Auto Sudo: on"));
    prints(&mut h, web, "$ sudo apt update\n");
    assert!(h.passwords_sent().is_empty());
    prints(&mut h, web, PROMPT);
    assert_eq!(h.passwords_sent(), vec![web]);
    // The same prompt still on screen isn't filled twice.
    prints(&mut h, web, "");
    assert_eq!(h.passwords_sent(), vec![web]);
    assert!(panel_texts(&h).contains(&"web-1: 1 filled".to_string()));
}

#[test]
fn stops_after_wrong_password() {
    let (mut h, web) = plugin();
    prints(&mut h, web, PROMPT);
    // The newline after the hidden input, then sudo's answer seconds later.
    prints(&mut h, web, "\n");
    prints(&mut h, web, &format!("Sorry, try again.\n{PROMPT}"));
    assert_eq!(h.passwords_sent(), vec![web], "no second try on its own");
    // The user types it; sudo runs, and a later sudo is filled again.
    prints(&mut h, web, "\nHit:1 http://archive.ubuntu.com\n$ ");
    prints(&mut h, web, &format!("sudo ls\n{PROMPT}"));
    assert_eq!(h.passwords_sent(), vec![web, web]);
}

#[test]
fn does_nothing_when_disabled() {
    let (mut h, web) = plugin();
    h.toggle("enabled", false);
    assert_eq!(h.status_text(0).as_deref(), Some("Auto Sudo: off"));
    assert_eq!(
        h.stored().get("enabled").map(Vec::as_slice),
        Some(&b"false"[..])
    );
    prints(&mut h, web, PROMPT);
    assert!(h.passwords_sent().is_empty());
}

#[test]
fn reports_missing_login() {
    let mut h = Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build");
    let web = ssh("web-1");
    let id = web.id;
    h.session_active(web);
    h.advance(Duration::ZERO);
    prints(&mut h, id, PROMPT);
    assert!(h.passwords_sent().is_empty());
    assert!(
        panel_texts(&h).contains(&"Last error: no saved login for this session".to_string()),
        "{:?}",
        panel_texts(&h)
    );
}

#[test]
fn ignores_unwatched_session() {
    let mut h = Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build");
    h.approve_hosts(false);
    let web = ssh("web-1");
    let id = web.id;
    h.set_login(id, "budi", true);
    h.session_active(web);
    h.advance(Duration::ZERO);
    prints(&mut h, id, PROMPT);
    assert!(h.passwords_sent().is_empty());
    assert!(panel_texts(&h).contains(&"Last error: denied by the user".to_string()));
}
