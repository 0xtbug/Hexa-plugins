//! Hello Command in a fake Hexa. Run `cargo hexa build` first.

use hexa_plugin_test::{Harness, Level, wasm_path};

fn plugin() -> Harness {
    Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build")
}

#[test]
fn registers_say_hello() {
    let h = plugin();
    let commands = h.commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].id, "say-hello");
    assert_eq!(commands[0].title, "Say hello");
}

#[test]
fn counts_its_runs_in_storage() {
    let mut h = plugin();
    h.run_command("say-hello");
    h.run_command("say-hello");
    assert_eq!(
        h.notifications(),
        [
            (Level::Info, "Hello! This ran 1 times.".to_string()),
            (Level::Info, "Hello! This ran 2 times.".to_string()),
        ]
    );
    assert_eq!(h.stored().get("count").map(Vec::as_slice), Some(&b"2"[..]));
}

#[test]
fn unknown_command_is_an_error() {
    let mut h = plugin();
    h.run_command("nope");
    let (level, text) = h.notifications().pop().expect("an error notification");
    assert_eq!(level, Level::Error);
    assert!(text.contains("nope"), "{text}");
}
