//! File Tools: items for the files in the SFTP tab. "Edit in VS Code" opens
//! a file of this PC as it is; one on a server is copied into the plugin's
//! folder first, and each time it is saved there it goes back.

mod shell;

use std::cell::RefCell;

use hexa_plugin_sdk::requests::Pending;
use hexa_plugin_sdk::ui::{self, FilePick, MenuPick, MenuPlace, menu_item};
use hexa_plugin_sdk::{
    Level, Plugin, clipboard, export_plugin, files, host, programs, remote, sessions, sftp, timers,
};

/// How often edited copies are compared, in milliseconds.
const LOOK_EVERY: u32 = 2000;

/// A server's file open in the editor.
struct Edited {
    session: u64,
    path: String,
    /// The copy, inside the plugin's folder.
    copy: String,
    /// What the server has.
    data: Vec<u8>,
}

#[derive(Default)]
struct State {
    /// Files being fetched: the session and path of each.
    fetching: Pending<(u64, String)>,
    edited: Vec<Edited>,
    copies: u32,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

struct FileTools;

impl Plugin for FileTools {
    fn init() -> Result<(), String> {
        timers::set_interval(LOOK_EVERY);
        ui::set_menu(&[
            menu_item(MenuPlace::Sftp, "edit", "Edit in VS Code"),
            menu_item(MenuPlace::Sftp, "compress", "Compress to .tar.gz"),
            menu_item(MenuPlace::Sftp, "path", "Copy the path"),
        ])
    }

    fn on_menu_picked(pick: MenuPick) {
        let done = match pick.id.as_str() {
            "edit" => pick.files.iter().try_for_each(|f| edit(f, pick.host)),
            "compress" => compress(&pick),
            _ => {
                let paths: Vec<&str> = pick.files.iter().map(|f| f.path.as_str()).collect();
                clipboard::write(&paths.join("\n"))
            }
        };
        report(done);
    }

    fn on_sftp_read(request: u32, result: Result<Vec<u8>, String>) {
        let file = STATE.with_borrow_mut(|s| s.fetching.take(request));
        if let Some((session, path)) = file {
            report(result.and_then(|data| open_copy(session, path, data)));
        }
    }

    fn on_timer(_: u32) {
        STATE.with_borrow_mut(|s| {
            for file in &mut s.edited {
                // An editor may be in the middle of saving; the next look
                // sees the whole file.
                let Ok(now) = files::read(&file.copy) else {
                    continue;
                };
                if now == file.data {
                    continue;
                }
                match sftp::write(file.session, &file.path, &now) {
                    Ok(_) => file.data = now,
                    Err(why) => host::notify(Level::Error, &format!("{}: {why}", file.path)),
                }
            }
        });
    }

    fn on_sftp_done(_: u32, result: Result<(), String>) {
        if result.is_ok() {
            host::notify(Level::Success, "Saved on the server.");
            ui::reload_files();
        }
        report(result);
    }

    fn on_exec_done(_: u32, result: Result<remote::Output, String>) {
        report(result.and_then(|out| match out.exit_code {
            Some(0) => {
                ui::reload_files();
                Ok(())
            }
            _ => Err(String::from_utf8_lossy(&out.stderr).trim().to_string()),
        }));
    }

    fn on_program_done(_: u32, result: Result<remote::Output, String>) {
        report(result.map(drop));
    }
}

/// An SSH session on the host the SFTP tab is connected to.
fn session_on(host: Option<u64>) -> Result<u64, String> {
    let host = host.and_then(|id| i64::try_from(id).ok());
    sessions::all()
        .into_iter()
        .find(|s| host.is_some() && s.host_id == host && s.connected)
        .map(|s| s.id)
        .ok_or_else(|| "Open a terminal on this host first.".into())
}

fn edit(file: &FilePick, host: Option<u64>) -> Result<(), String> {
    if file.on_this_pc {
        return open_editor(&file.path);
    }
    if file.is_folder {
        return Err("Pick a file, not a folder.".into());
    }
    let session = session_on(host)?;
    let request = sftp::read(session, &file.path)?;
    STATE.with_borrow_mut(|s| s.fetching.insert(request, (session, file.path.clone())));
    Ok(())
}

fn open_copy(session: u64, path: String, data: Vec<u8>) -> Result<(), String> {
    let copy = STATE.with_borrow_mut(|s| {
        s.edited.retain(|f| f.session != session || f.path != path);
        s.copies += 1;
        // A folder each, so equal names don't meet.
        format!("{}/{}", s.copies, local_name(shell::split(&path).1))
    });
    files::write(&copy, &data)?;
    let full = format!("{}/{copy}", files::folder()?);
    STATE.with_borrow_mut(|s| {
        s.edited.push(Edited {
            session,
            path,
            copy,
            data,
        })
    });
    open_editor(&full)
}

/// Windows doesn't take every name a server does.
fn local_name(name: &str) -> String {
    let bad = |c: char| c.is_control() || "\\:*?\"<>|".contains(c);
    name.replace(bad, "_")
}

fn open_editor(path: &str) -> Result<(), String> {
    let command = programs::Command {
        program: "code".into(),
        args: vec![path.into()],
        cwd: None,
        env: Vec::new(),
    };
    programs::run(&command, b"", 30_000).map(drop)
}

fn compress(pick: &MenuPick) -> Result<(), String> {
    let there = pick.files.iter().filter(|f| !f.on_this_pc);
    let paths: Vec<&str> = there.map(|f| f.path.as_str()).collect();
    let command = shell::compress(&paths).ok_or("This works on the server's files.")?;
    remote::exec(session_on(pick.host)?, &command, 10 * 60 * 1000).map(drop)
}

/// Shows why something failed.
fn report(result: Result<(), String>) {
    if let Err(why) = result {
        host::notify(Level::Error, &why);
    }
}

export_plugin!(FileTools);
