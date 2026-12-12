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
    assert!(
        !panel_texts(&h).contains(&"[Import from this server]".to_string()),
        "{:?}",
        panel_texts(&h)
    );
    import(&mut h);
    assert!(h.execs().is_empty());
}

const RESOURCES: &str = r#"{"data":[
    {"type":"qemu","vmid":100,"node":"pve","name":"web","status":"running","tags":"prod"},
    {"type":"lxc","vmid":200,"node":"pve","name":"dns","status":"running"},
    {"type":"qemu","vmid":102,"node":"pve","name":"old","status":"stopped"},
    {"type":"storage","id":"storage/pve/local"}]}"#;
const QEMU: &str = r#"{"data":{"result":[{"ip-addresses":[{"ip-address":"10.0.0.11","ip-address-type":"ipv4"}]}]}}"#;
const LXC: &str = r#"{"data":[{"name":"eth0","inet":"10.0.0.21/24"}]}"#;
const API: &str = "https://192.168.1.10:8006/api2/json";

/// A fake Proxmox answering the resources and both guests' interfaces.
fn fake_proxmox(h: &mut Harness) {
    h.on_http(
        &format!("{API}/cluster/resources"),
        200,
        RESOURCES.as_bytes(),
    );
    h.on_http(
        &format!("{API}/nodes/pve/qemu/100/agent/network-get-interfaces"),
        200,
        QEMU.as_bytes(),
    );
    h.on_http(
        &format!("{API}/nodes/pve/lxc/200/interfaces"),
        200,
        LXC.as_bytes(),
    );
}

/// Fills in the API form and saves it.
fn save_api(h: &mut Harness, minutes: &str) {
    h.input("api-address", "192.168.1.10");
    h.input("api-token", "hexa@pve!import");
    h.input("api-secret", "s3cret");
    h.input("api-minutes", minutes);
    h.click("api-save");
}

/// Lets the requests and the sync answer.
fn settle(h: &mut Harness) {
    for _ in 0..6 {
        h.advance(Duration::ZERO);
    }
}

#[test]
fn api_imports_guests_without_ssh() {
    let mut h = plugin();
    h.session_active(local_shell());
    fake_proxmox(&mut h);
    save_api(&mut h, "15");
    settle(&mut h);
    let synced = h.synced();
    assert_eq!(synced.len(), 1, "{:?}", panel_texts(&h));
    let (group, via, entries) = &synced[0];
    assert_eq!(group, "Proxmox: 192.168.1.10:8006");
    assert_eq!(*via, None, "hosts connect directly");
    let hosts: Vec<(&str, &str)> = entries
        .iter()
        .map(|e| (e.label.as_str(), e.address.as_str()))
        .collect();
    assert_eq!(hosts, [("web", "10.0.0.11"), ("dns", "10.0.0.21")]);
    for fetch in h.fetches() {
        assert!(
            fetch.headers.contains(&(
                "Authorization".to_string(),
                "PVEAPIToken=hexa@pve!import=s3cret".to_string()
            )),
            "{fetch:?}"
        );
        assert_eq!(fetch.method, "GET");
    }
    let texts = panel_texts(&h);
    assert!(
        texts.contains(&"2 added, 0 updated, 0 removed".to_string()),
        "{texts:?}"
    );
    assert!(texts.contains(&"old: stopped".to_string()), "{texts:?}");
    let stored = String::from_utf8(h.stored()["api"].clone()).unwrap();
    assert!(stored.contains("192.168.1.10:8006"), "{stored}");
}

#[test]
fn api_syncs_again_on_its_schedule() {
    let mut h = plugin();
    fake_proxmox(&mut h);
    save_api(&mut h, "15");
    settle(&mut h);
    let resources = |h: &Harness| {
        h.fetches()
            .iter()
            .filter(|f| f.url.contains("/cluster/resources"))
            .count()
    };
    assert_eq!(resources(&h), 1);
    h.advance(Duration::from_secs(14 * 60));
    settle(&mut h);
    assert_eq!(resources(&h), 1);
    h.advance(Duration::from_secs(60));
    settle(&mut h);
    assert_eq!(resources(&h), 2);
    assert_eq!(h.synced().len(), 2);
}

#[test]
fn api_refused_token_says_so() {
    let mut h = plugin();
    h.on_http(&format!("{API}/cluster/resources"), 401, b"");
    save_api(&mut h, "0");
    settle(&mut h);
    assert!(h.synced().is_empty());
    let texts = panel_texts(&h);
    assert!(
        texts.iter().any(|t| t.contains("refused the API token")),
        "{texts:?}"
    );
}

#[test]
fn api_form_checks_what_was_typed() {
    let mut h = plugin();
    h.input("api-address", "192.168.1.10");
    h.input("api-token", "hexa");
    h.input("api-secret", "s");
    h.click("api-save");
    settle(&mut h);
    assert!(h.fetches().is_empty());
    assert!(!h.stored().contains_key("api"));
    let texts = panel_texts(&h);
    assert!(
        texts.iter().any(|t| t.contains("user@realm!name")),
        "{texts:?}"
    );
}

#[test]
fn api_secret_is_not_shown_once_saved() {
    let mut h = plugin();
    fake_proxmox(&mut h);
    save_api(&mut h, "15");
    settle(&mut h);
    let panel = h.panel().unwrap();
    for widget in &panel.widgets {
        if let Widget::Input { value, .. } = widget {
            assert!(!value.contains("s3cret"), "{widget:?}");
        }
    }
    assert!(!h.panel_json().contains("s3cret"));
}

#[test]
fn api_forget_stops_syncing() {
    let mut h = plugin();
    fake_proxmox(&mut h);
    save_api(&mut h, "15");
    settle(&mut h);
    h.click("api-forget");
    assert!(!h.stored().contains_key("api"));
    h.advance(Duration::from_secs(60 * 60));
    settle(&mut h);
    assert_eq!(h.synced().len(), 1);
    assert!(panel_texts(&h).contains(&"[Save and sync]".to_string()));
}
