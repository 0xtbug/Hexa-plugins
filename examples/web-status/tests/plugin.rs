//! Web Status against a fake web server. Run `cargo hexa build` first.

use std::time::Duration;

use hexa_plugin_test::{Harness, wasm_path};

const URL: &str = "https://www.githubstatus.com/";

fn plugin() -> Harness {
    Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build")
}

fn answer(text: &str) -> Vec<u8> {
    format!(r#"{{"status":{{"indicator":"none","description":"{text}"}}}}"#).into_bytes()
}

#[test]
fn shows_the_status_and_tells_when_it_changes() {
    let mut h = plugin();
    h.on_http(URL, 200, &answer("All Systems Operational"));
    h.advance(Duration::from_secs(300));
    h.advance(Duration::ZERO);
    assert_eq!(
        h.status_text(0).as_deref(),
        Some("GitHub: All Systems Operational")
    );
    assert!(h.notifications().is_empty());

    h.on_http(URL, 200, &answer("Major Outage"));
    h.advance(Duration::from_secs(300));
    h.advance(Duration::ZERO);
    assert_eq!(h.status_text(0).as_deref(), Some("GitHub: Major Outage"));
    assert_eq!(h.notifications().len(), 1);
}

#[test]
fn an_error_only_goes_to_the_log() {
    let mut h = plugin();
    h.on_http(URL, 503, b"");
    h.advance(Duration::from_secs(300));
    h.advance(Duration::ZERO);
    assert_eq!(h.status_text(0), None);
    assert!(h.notifications().is_empty());
    assert!(h.log_lines().iter().any(|l| l.contains("503")));
}
