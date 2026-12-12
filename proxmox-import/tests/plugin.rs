//! Proxmox Import in a fake Hexa. Run `cargo hexa build` first.

use std::time::Duration;

use hexa_plugin_test::{Harness, RemoteOutput, Widget, local_shell, ssh, wasm_path};

const FIXTURE: &str = include_str!("fixtures/pvesh-cluster.txt");

fn plugin() -> Harness {
    Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build")
}

fn panel_texts(h: &Harness) -> Vec<String> {
    h.panel()
        .expect("a panel")
        .widgets
        .iter()
        .filter_map(|w| match w {
            Widget::Text(text) | Widget::Heading(text) => Some(text.clone()),
            Widget::Button { label, .. } => Some(format!("[{label}]")),
            _ => None,
        })
        .collect()
}

/// Clicks import and lets the command and the sync answer.
fn import(h: &mut Harness) {
    h.click("import");
    h.advance(Duration::ZERO);
    h.advance(Duration::ZERO);
}

#[test]
fn imports_from_node() {
    let mut h = plugin();
    let pve = ssh("pve");
    let session = pve.id;
    h.session_active(pve);
    h.on_exec("sh -c", FIXTURE);
    import(&mut h);
    let synced = h.synced();
    assert_eq!(synced.len(), 1);
    let (group, via, entries) = &synced[0];
    assert_eq!(group, "Proxmox: pve");
    assert_eq!(*via, Some(session));
    assert_eq!(entries.len(), 2);
    let texts = panel_texts(&h);
    assert!(
        texts.contains(&"2 added, 0 updated, 0 removed".to_string()),
        "{texts:?}"
    );
    assert!(texts.contains(&"old: stopped".to_string()), "{texts:?}");
    assert_eq!(h.execs().len(), 1);
}

#[test]
fn reimport_removes_a_deleted_guest() {
    let mut h = plugin();
    h.session_active(ssh("pve"));
    h.on_exec("sh -c", FIXTURE);
    import(&mut h);
    // The container is stopped now, so it leaves the group.
    let second = FIXTURE.replace(
        r#""status":"running","tags":"cache""#,
        r#""status":"stopped","tags":"cache""#,
    );
    h.on_exec("sh -c", &second);
    import(&mut h);
    assert!(
        panel_texts(&h).contains(&"0 added, 0 updated, 1 removed".to_string()),
        "{:?}",
        panel_texts(&h)
    );
}

#[test]
fn reports_missing_pvesh() {
    let mut h = plugin();
    h.session_active(ssh("web-1"));
    h.on_exec_output(
        "sh -c",
        RemoteOutput {
            exit_code: Some(127),
            stdout: Vec::new(),
            stderr: b"pvesh not found\n".to_vec(),
        },
    );
    import(&mut h);
    assert!(h.synced().is_empty());
    assert!(
        panel_texts(&h).contains(&"Import failed: pvesh not found".to_string()),
        "{:?}",
        panel_texts(&h)
    );
}

#[test]
fn button_disabled_without_ssh() {
    let mut h = plugin();
    h.session_active(local_shell());
    assert!(!panel_texts(&h).iter().any(|t| t.starts_with('[')));
    import(&mut h);
    assert!(h.execs().is_empty());
}
