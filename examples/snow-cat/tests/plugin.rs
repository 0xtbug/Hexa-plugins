//! Snow Cat in a fake Hexa, frame by frame. Run `cargo hexa build` first.

use hexa_plugin_test::{DecorChange, Harness, WorldState, wasm_path};

fn plugin() -> Harness {
    Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build")
}

fn frame(mouse: Option<(f32, f32)>, idle_ms: u32) -> WorldState {
    WorldState {
        width: 800.0,
        height: 600.0,
        mouse,
        idle_ms,
    }
}

/// The newest move and animation speed asked for.
fn last_move_and_fps(h: &Harness) -> (f32, u32) {
    let decor = h.decor();
    let speed = decor.iter().rev().find_map(|c| match c {
        DecorChange::MoveTo { speed, .. } => Some(*speed),
        _ => None,
    });
    let fps = decor.iter().rev().find_map(|c| match c {
        DecorChange::Play { fps, .. } => Some(*fps),
        _ => None,
    });
    (speed.expect("a move"), fps.expect("an animation"))
}

#[test]
fn snow_starts_and_the_cat_appears() {
    let h = plugin();
    let decor = h.decor();
    assert!(
        matches!(&decor[0], DecorChange::StartParticles(p) if p.count == 140),
        "{decor:?}"
    );
    assert!(decor.iter().any(|c| matches!(c, DecorChange::Spawn { .. })));
    assert!(h.stopped().is_none());
}

#[test]
fn cat_chases_the_mouse() {
    let mut h = plugin();
    h.tick(frame(Some((700.0, 300.0)), 0));
    assert_eq!(last_move_and_fps(&h), (160.0, 8));
}

#[test]
fn cat_sleeps_when_idle() {
    let mut h = plugin();
    h.tick(frame(None, 0));
    h.tick(frame(None, 10 * 60 * 1000));
    assert_eq!(last_move_and_fps(&h), (0.0, 1));
}
