//! Careful Typing: looks at what is typed in SSH sessions before it is
//! sent. A dangerous command waits for a yes, and earlier commands complete
//! the line (take one with Right or End).
//!
//! This catches slips. It is no protection against someone who wants to do
//! harm: Hexa lets a line through when a plugin doesn't answer in time.

mod rules;

use std::cell::RefCell;

use hexa_plugin_sdk::terminal::{self, Line, LineAnswer};
use hexa_plugin_sdk::{Level, Plugin, export_plugin, host, kv, sessions, ui};

#[derive(Default)]
struct State {
    history: Vec<String>,
    /// The line held, and the question about it.
    asking: Option<(u32, u32, String)>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::default();
}

struct CarefulTyping;

impl Plugin for CarefulTyping {
    fn init() -> Result<(), String> {
        let saved = kv::get_str("history").unwrap_or_default();
        STATE.with_borrow_mut(|s| s.history = saved.lines().map(String::from).collect());
        sessions::all().iter().for_each(watch);
        Ok(())
    }

    fn on_session_opened(session: sessions::Session) {
        watch(&session);
    }

    fn on_line_changed(line: Line) {
        let Some(typed) = line.input else { return };
        STATE.with_borrow(|s| {
            // A session closing meanwhile is no reason to complain.
            let _ = terminal::suggest(line.session, rules::completion(&s.history, &typed));
        });
    }

    fn on_line_entered(id: u32, line: Line) -> LineAnswer {
        // Without knowing where the prompt ends, only the end of the line
        // is certain, so nothing is asked or kept.
        let Some(typed) = line.input else {
            return LineAnswer::Send;
        };
        let Some(why) = rules::danger(&typed) else {
            keep(&typed);
            return LineAnswer::Send;
        };
        let question = ui::confirm("Send this command?", &format!("{}\n\n{why}", typed.trim()));
        STATE.with_borrow_mut(|s| s.asking = Some((question, id, typed)));
        LineAnswer::Hold
    }

    fn on_confirmed(question: u32, yes: bool) {
        let asked = STATE.with_borrow_mut(|s| s.asking.take_if(|(q, ..)| *q == question));
        let Some((_, line, typed)) = asked else {
            return;
        };
        let answer = if yes {
            LineAnswer::Send
        } else {
            LineAnswer::Drop
        };
        match terminal::answer_line(line, &answer) {
            Ok(()) if yes => keep(&typed),
            Ok(()) => {}
            Err(why) => host::notify(Level::Warning, &why),
        }
    }
}

fn watch(session: &sessions::Session) {
    if session.kind == sessions::Kind::Ssh
        && let Err(why) = terminal::intercept(session.id)
    {
        host::log(Level::Warning, &why);
    }
}

fn keep(typed: &str) {
    let changed = STATE
        .with_borrow_mut(|s| rules::remember(&mut s.history, typed).then(|| s.history.join("\n")));
    if let Some(Err(why)) = changed.map(|text| kv::set_str("history", &text)) {
        host::log(Level::Warning, &why);
    }
}

export_plugin!(CarefulTyping);
