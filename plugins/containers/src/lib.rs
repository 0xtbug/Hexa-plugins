//! Containers: a new kind of connection. The list comes from `docker ps`,
//! on the server of the session in front or on this PC, and a click opens a
//! shell in a container as a terminal tab. The same few lines work for
//! `kubectl exec`, `lxc exec` or `mosh`.

mod docker;

use std::cell::RefCell;

use docker::Container;
use hexa_plugin_sdk::commands::{self, Command};
use hexa_plugin_sdk::ui::{self, ButtonStyle, Color, PanelBuilder, table_row};
use hexa_plugin_sdk::{Level, Plugin, export_plugin, host, programs, remote, sessions, terminals};

const TAB: &str = "containers";

/// Whose containers the tab shows.
#[derive(Clone, Default, PartialEq)]
enum Place {
    #[default]
    ThisPc,
    Server {
        session: u64,
        name: String,
    },
}

#[derive(Default)]
struct State {
    place: Place,
    found: Vec<Container>,
    /// Waiting for the list, or why there is none.
    note: Option<String>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

struct Containers;

impl Plugin for Containers {
    fn init() -> Result<(), String> {
        let command = |id: &str, title: &str| Command {
            id: id.into(),
            title: title.into(),
            keywords: vec!["docker".into(), "exec".into(), "shell".into()],
            shortcut: None,
        };
        commands::register(&command("server", "Containers on this server"))?;
        commands::register(&command("pc", "Containers on this PC"))
    }

    fn run_command(id: String) -> Result<(), String> {
        let place = match id.as_str() {
            "server" => server()?,
            _ => Place::ThisPc,
        };
        STATE.with_borrow_mut(|s| {
            *s = State {
                place,
                ..State::default()
            }
        });
        list()?;
        ui::open_tab(TAB)
    }

    fn on_click(id: String) {
        let done = if id == "refresh" { list() } else { open(&id) };
        report(done);
    }

    fn on_exec_done(_: u32, result: Result<remote::Output, String>) {
        listed(result);
    }

    fn on_program_done(_: u32, result: Result<remote::Output, String>) {
        listed(result);
    }

    fn on_terminal_opened(_: u32, result: Result<u64, String>) {
        report(result.map(drop));
    }
}

fn server() -> Result<Place, String> {
    match sessions::active() {
        Some(s) if s.kind == sessions::Kind::Ssh => Ok(Place::Server {
            session: s.id,
            name: s.label,
        }),
        _ => Err("Open an SSH session first.".into()),
    }
}

fn docker_here(args: Vec<String>) -> programs::Command {
    programs::Command {
        program: "docker".into(),
        args,
        cwd: None,
        env: Vec::new(),
    }
}

fn list() -> Result<(), String> {
    let place = STATE.with_borrow_mut(|s| {
        s.note = Some("Asking Docker\u{2026}".into());
        s.place.clone()
    });
    match place {
        Place::ThisPc => {
            let args = docker::LIST.map(String::from).to_vec();
            programs::run(&docker_here(args), b"", 15_000)?;
        }
        Place::Server { session, .. } => {
            remote::exec(session, &docker::list_command(), 15_000)?;
        }
    }
    draw()
}

fn listed(result: Result<remote::Output, String>) {
    STATE.with_borrow_mut(|s| {
        s.found.clear();
        s.note = match result {
            Ok(out) if out.exit_code == Some(0) => {
                s.found = docker::parse(&String::from_utf8_lossy(&out.stdout));
                s.found
                    .is_empty()
                    .then(|| "No containers are running.".into())
            }
            Ok(out) => Some(String::from_utf8_lossy(&out.stderr).trim().to_string()),
            Err(why) => Some(why),
        };
    });
    report(draw());
}

fn open(id: &str) -> Result<(), String> {
    let (place, name) = STATE.with_borrow(|s| {
        let found = s.found.iter().find(|c| c.id == id);
        (s.place.clone(), found.map(|c| c.name.clone()))
    });
    let name = name.ok_or("That container is gone.")?;
    let source = match place {
        Place::ThisPc => terminals::Source::Program(docker_here(docker::shell(id))),
        Place::Server { session, .. } => {
            terminals::Source::Remote((session, docker::shell_command(id)))
        }
    };
    terminals::open(&name, &source).map(drop)
}

fn draw() -> Result<(), String> {
    STATE.with_borrow(|s| {
        let place = match &s.place {
            Place::ThisPc => "This PC",
            Place::Server { name, .. } => name,
        };
        let rows = s
            .found
            .iter()
            .map(|c| table_row(&c.id, &[&c.name, &c.image, &c.status]))
            .collect();
        let page = PanelBuilder::new("Containers").id(TAB).flow(|bar| {
            bar.styled_button("refresh", "Refresh", ButtonStyle::Quiet, Some("refresh-cw"))
                .colored(place, Color::Muted)
        });
        match &s.note {
            Some(note) => page.text(note),
            None => page.table(&["Name", "Image", "Status"], rows),
        }
        .show_as_tab()
    })
}

/// Shows why something failed.
fn report(result: Result<(), String>) {
    if let Err(why) = result {
        host::notify(Level::Error, &why);
    }
}

export_plugin!(Containers);
