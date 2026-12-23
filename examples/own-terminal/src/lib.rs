//! Own Terminal: the plugin is the other end of a terminal tab. What a new
//! kind of connection needs: open a tab, show what comes in, and handle
//! what the user types.

use std::cell::RefCell;
use std::collections::HashMap;

use hexa_plugin_sdk::commands::{self, Command};
use hexa_plugin_sdk::terminals::{self, Source};
use hexa_plugin_sdk::{Level, Plugin, export_plugin, host};

const PROMPT: &str = "\x1b[32mecho>\x1b[0m ";

thread_local! {
    /// What has been typed on the current line of each open terminal.
    static LINES: RefCell<HashMap<u64, String>> = RefCell::default();
}

struct OwnTerminal;

impl Plugin for OwnTerminal {
    fn init() -> Result<(), String> {
        commands::register(&Command {
            id: "open".into(),
            title: "Open an echo terminal".into(),
            keywords: Vec::new(),
            shortcut: None,
        })
    }

    fn run_command(_: String) -> Result<(), String> {
        terminals::open("Echo", &Source::Plugin).map(drop)
    }

    fn on_terminal_opened(_: u32, result: Result<u64, String>) {
        match result {
            Ok(session) => {
                LINES.with_borrow_mut(|l| l.insert(session, String::new()));
                print(session, &format!("Type something, or exit.\r\n{PROMPT}"));
            }
            Err(why) => host::notify(Level::Error, &why),
        }
    }

    // Raw keys: nothing shows until the plugin writes it.
    fn on_terminal_input(session: u64, data: Vec<u8>) {
        for ch in String::from_utf8_lossy(&data).chars() {
            key(session, ch);
        }
    }

    fn on_terminal_closed(session: u64) {
        LINES.with_borrow_mut(|l| l.remove(&session));
    }
}

fn key(session: u64, ch: char) {
    match ch {
        '\r' => {
            let line = LINES.with_borrow_mut(|l| l.insert(session, String::new()));
            match line.as_deref() {
                Some("exit") => {
                    let _ = terminals::finish(session, Some("Goodbye."));
                }
                line => print(session, &format!("\r\n{}\r\n{PROMPT}", line.unwrap_or(""))),
            }
        }
        // Backspace: step back, blank the character, step back again.
        '\x7f' => {
            let gone = LINES.with_borrow_mut(|l| l.get_mut(&session).and_then(String::pop));
            if gone.is_some() {
                print(session, "\x08 \x08");
            }
        }
        ch if !ch.is_control() => {
            LINES.with_borrow_mut(|l| l.entry(session).or_default().push(ch));
            print(session, &ch.to_string());
        }
        _ => {}
    }
}

/// Fails only once the terminal has ended; then there is nothing to show.
fn print(session: u64, text: &str) {
    let _ = terminals::write(session, text.as_bytes());
}

export_plugin!(OwnTerminal);
