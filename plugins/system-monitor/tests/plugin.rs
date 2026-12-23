//! System Monitor in a fake Hexa. Run `cargo hexa build` first; set
//! UPDATE_SNAPSHOTS=1 to rewrite `tests/snapshots/panel.json`.

use std::time::Duration;

use hexa_plugin_test::{
    Disk, Harness, LocalStats, RemoteOutput, Widget, local_shell, ssh, wasm_path,
};

const COMMAND: &str =
    "cat /proc/stat /proc/meminfo /proc/net/dev /proc/uptime /proc/loadavg; df -kP /";
const FIRST: &str = include_str!("fixtures/proc-ubuntu.txt");
const SECOND: &str = include_str!("fixtures/proc-ubuntu-2.txt");
const TWO_SECONDS: Duration = Duration::from_secs(2);

fn plugin() -> Harness {
    Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build")
}

/// Two samples from `web-1`, two seconds apart.
fn two_samples() -> Harness {
    let mut h = plugin();
    h.session_active(ssh("web-1"));
    h.on_exec(COMMAND, FIRST);
    h.advance(TWO_SECONDS);
    h.advance(Duration::ZERO);
    assert_eq!(h.status_text(0).as_deref(), Some("RAM 3.1/7.7 GB"));
    h.on_exec(COMMAND, SECOND);
    h.advance(TWO_SECONDS);
    h.advance(Duration::ZERO);
    h
}

fn chart_points(h: &Harness, prefix: &str) -> Vec<f32> {
    let panel = h.panel().expect("a panel");
    panel
        .widgets
        .iter()
        .find_map(|w| match w {
            Widget::Chart { label, points } if label.starts_with(prefix) => Some(points.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

#[test]
fn status_after_two_samples() {
    let h = two_samples();
    assert_eq!(
        h.status_text(0).as_deref(),
        Some("CPU 12% · RAM 3.1/7.7 GB · ↑ 20 KB/s ↓ 1.2 MB/s")
    );
    let item = h.status(0).expect("a status item");
    assert_eq!(item.tooltip.as_deref(), Some("System Monitor: web-1"));
    assert_eq!(item.opens_panel.as_deref(), Some("main"));
    assert_eq!(h.execs().len(), 2);
    assert!(
        h.execs()
            .iter()
            .all(|(label, cmd)| label == "web-1" && cmd == COMMAND)
    );
}

#[test]
fn switching_to_local_clears_history() {
    let mut h = two_samples();
    assert_eq!(chart_points(&h, "CPU").len(), 1);
    h.session_active(local_shell());
    h.set_local(LocalStats {
        cpu_percent: 50.0,
        cores: 8,
        mem_used: 4 << 30,
        mem_total: 16 << 30,
        disks: vec![Disk {
            mount: "C:\\".into(),
            used: 100 << 30,
            total: 500 << 30,
        }],
        ..LocalStats::default()
    });
    h.advance(TWO_SECONDS);
    assert_eq!(h.status_text(0).as_deref(), Some("CPU 50% · RAM 4.0/16 GB"));
    assert_eq!(chart_points(&h, "CPU"), [50.0]);
    assert_eq!(h.execs().len(), 2, "no command on a local session");
}

#[test]
fn non_linux_server_shows_not_available() {
    let mut h = plugin();
    h.session_active(ssh("mac-mini"));
    h.on_exec_output(
        COMMAND,
        RemoteOutput {
            exit_code: Some(1),
            stdout: b"Filesystem 512-blocks Used Available Capacity Mounted on\n".to_vec(),
            stderr: b"cat: /proc/stat: No such file or directory\n".to_vec(),
        },
    );
    h.advance(TWO_SECONDS);
    h.advance(Duration::ZERO);
    assert_eq!(
        h.status_text(0).as_deref(),
        Some("not available on mac-mini")
    );
    let json = h.panel_json();
    assert!(json.contains("No such file or directory"), "{json}");
    assert!(!json.contains("\"bar\""), "no numbers: {json}");
}

#[test]
fn refused_server_shows_not_available() {
    let mut h = plugin();
    h.approve_hosts(false);
    h.session_active(ssh("db-1"));
    h.advance(TWO_SECONDS);
    h.advance(Duration::ZERO);
    assert_eq!(h.status_text(0).as_deref(), Some("not available on db-1"));
    assert!(h.panel_json().contains("denied by the user"));
}

#[test]
fn panel_snapshot() {
    let h = two_samples();
    let json = h.panel_json();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/snapshots/panel.json");
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
        std::fs::write(path, &json).expect("writing the snapshot");
    }
    let expected = std::fs::read_to_string(path).expect("no snapshot: run with UPDATE_SNAPSHOTS=1");
    assert_eq!(json, expected.replace("\r\n", "\n"));
}
