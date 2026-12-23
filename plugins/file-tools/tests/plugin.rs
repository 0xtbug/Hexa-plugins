//! File Tools in a fake Hexa. Run `cargo hexa build` first.

use std::time::Duration;

use hexa_plugin_test::{FilePick, Harness, ssh, wasm_path};

fn file(path: &str, on_this_pc: bool) -> FilePick {
    FilePick {
        path: path.into(),
        is_folder: false,
        on_this_pc,
    }
}

/// With a session on host 1.
fn plugin() -> (Harness, u64) {
    let mut h = Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build");
    let web = ssh("web");
    let id = web.id;
    h.session_active(web);
    h.on_program("code", "");
    (h, id)
}

#[test]
fn saving_a_server_file_sends_it_back() {
    let (mut h, web) = plugin();
    h.remote_file(web, "/etc/app.conf", b"a=1");
    h.pick_file_menu("edit", Some(1), vec![file("/etc/app.conf", false)]);
    h.advance(Duration::ZERO);
    let opened = h.programs()[0].args[0].clone();
    assert!(opened.ends_with("1/app.conf"), "{opened}");
    std::fs::write(h.files_dir().join("1/app.conf"), "a=2").unwrap();
    h.advance(Duration::from_secs(2));
    h.advance(Duration::from_secs(2));
    assert_eq!(h.remote_file_data(web, "/etc/app.conf").unwrap(), b"a=2");
    assert_eq!(h.file_reloads(), 1);
}

#[test]
fn files_of_this_pc_open_as_they_are() {
    let (mut h, _) = plugin();
    h.pick_file_menu("edit", None, vec![file("C:\\notes.txt", true)]);
    assert_eq!(h.programs()[0].args, ["C:\\notes.txt"]);
}

#[test]
fn compressing_runs_on_the_server() {
    let (mut h, _) = plugin();
    h.on_exec("cd '/srv' && tar -czf 'a.tar.gz' -- 'a'", "");
    h.pick_file_menu("compress", Some(1), vec![file("/srv/a", false)]);
    h.advance(Duration::ZERO);
    assert_eq!(h.file_reloads(), 1);
    assert!(h.notifications().is_empty());
    h.pick_file_menu("compress", Some(9), vec![file("/srv/a", false)]);
    assert!(h.notifications()[0].1.contains("terminal on this host"));
}

#[test]
fn paths_go_to_the_clipboard() {
    let (mut h, _) = plugin();
    let picked = vec![file("/a", false), file("/b", false)];
    h.pick_file_menu("path", Some(1), picked);
    assert_eq!(h.clipboard().as_deref(), Some("/a\n/b"));
}
