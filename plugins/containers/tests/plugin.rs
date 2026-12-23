//! Containers in a fake Hexa. Run `cargo hexa build` first.

use std::time::Duration;

use hexa_plugin_test::{Harness, TerminalSource, ssh, wasm_path};

const LIST: &str = "ab12\tweb\tnginx\tUp 3 days\n";

fn plugin() -> Harness {
    Harness::load(wasm_path!()).expect("build the plugin first: cargo hexa build")
}

#[test]
fn a_click_opens_a_shell_on_the_server() {
    let mut h = plugin();
    h.run_command("server");
    assert!(h.notifications()[0].1.contains("SSH session first"));
    let web = ssh("prod");
    let session = web.id;
    h.session_active(web);
    h.on_exec("docker ps", LIST);
    h.run_command("server");
    h.advance(Duration::ZERO);
    assert_eq!(h.open_tabs(), ["containers"]);
    h.click("ab12");
    h.advance(Duration::ZERO);
    let (_, source) = h.terminals()[0].clone();
    let TerminalSource::Remote {
        session: s,
        command,
    } = source
    else {
        panic!("{source:?}");
    };
    assert_eq!(s, session);
    assert!(command.starts_with("docker exec -it ab12 sh"), "{command}");
}

#[test]
fn this_pc_uses_its_own_docker() {
    let mut h = plugin();
    h.on_program("docker ps", LIST);
    h.run_command("pc");
    h.advance(Duration::ZERO);
    h.click("ab12");
    h.advance(Duration::ZERO);
    let (_, source) = h.terminals()[0].clone();
    let TerminalSource::Program(command) = source else {
        panic!("{source:?}");
    };
    assert_eq!(command.args[..3], ["exec", "-it", "ab12"]);
    h.click("nope");
    assert!(h.notifications()[0].1.contains("gone"));
}

#[test]
fn a_failure_shows_in_the_tab() {
    let mut h = plugin();
    h.on_program_error("docker", "docker isn't installed");
    h.run_command("pc");
    h.advance(Duration::ZERO);
    let tab = format!("{:?}", h.tab("containers").unwrap());
    assert!(tab.contains("isn't installed"), "{tab}");
}
