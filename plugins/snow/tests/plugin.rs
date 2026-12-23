//! Snow in a fake Hexa. Run `cargo hexa build` first.

use hexa_plugin_test::{DecorChange, Harness, wasm_path};

#[test]
fn snow_falls_from_the_start() {
    let h = Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build");
    let decor = h.decor();
    assert!(
        matches!(&decor[..], [DecorChange::StartParticles(p)] if p.count == 140),
        "{decor:?}"
    );
    assert!(h.stopped().is_none());
}
