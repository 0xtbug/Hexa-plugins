//! Glass in a fake Hexa. Run `cargo hexa build` first.

use hexa_plugin_test::{Backdrop, Harness, Level, wasm_path};

fn plugin() -> Harness {
    Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build")
}

#[test]
fn registers_its_command() {
    let h = plugin();
    let commands = h.commands();
    assert_eq!(commands.len(), 1);
    assert_eq!(commands[0].title, "Toggle glass window");
}

#[test]
fn toggles_between_glass_and_opaque() {
    let mut h = plugin();
    assert_eq!(h.backdrop(), None);
    h.run_command("toggle");
    assert_eq!(h.backdrop(), Some((Backdrop::Mica, 0.8)));
    h.run_command("toggle");
    assert_eq!(h.backdrop(), Some((Backdrop::Opaque, 1.0)));
    h.run_command("toggle");
    assert_eq!(h.backdrop(), Some((Backdrop::Mica, 0.8)));
}

#[test]
fn unknown_command_is_an_error() {
    let mut h = plugin();
    h.run_command("nope");
    let (level, text) = h.notifications().pop().expect("an error notification");
    assert_eq!(level, Level::Error);
    assert!(text.contains("nope"), "{text}");
}
