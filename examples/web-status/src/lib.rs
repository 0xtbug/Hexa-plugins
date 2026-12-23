//! Web Status: asks a web API every 5 minutes, shows the answer in the
//! status bar, and tells the user when it changes.

use std::cell::RefCell;

use hexa_plugin_sdk::http::{self, Request, Response};
use hexa_plugin_sdk::{Level, Plugin, export_plugin, host, timers, ui};

const URL: &str = "https://www.githubstatus.com/api/v2/status.json";

thread_local! {
    static LAST: RefCell<Option<String>> = const { RefCell::new(None) };
}

struct WebStatus;

impl Plugin for WebStatus {
    fn init() -> Result<(), String> {
        timers::set_interval(5 * 60_000);
        fetch()
    }

    fn on_timer(_: u32) {
        if let Err(why) = fetch() {
            host::log(Level::Error, &why);
        }
    }

    fn on_http_done(_: u32, result: Result<Response, String>) {
        let status = result.and_then(|r| match r.status {
            200 => description(&String::from_utf8_lossy(&r.body)).ok_or("unexpected answer".into()),
            code => Err(format!("the server answered {code}")),
        });
        match status {
            Ok(status) => show(status),
            // Being offline isn't news; the log is enough.
            Err(why) => host::log(Level::Warning, &why),
        }
    }
}

fn fetch() -> Result<(), String> {
    http::fetch(&Request {
        method: "GET".into(),
        url: URL.into(),
        headers: vec![("accept".into(), "application/json".into())],
        body: Vec::new(),
    })
    .map(drop)
}

fn show(status: String) {
    let _ = ui::status(0, &format!("GitHub: {status}"), None);
    let before = LAST.replace(Some(status.clone()));
    if before.is_some_and(|before| before != status) {
        host::notify(Level::Info, &format!("GitHub: {status}"));
    }
}

/// The text after `"description":`. A plugin that reads more than one field
/// should use a JSON crate, such as `serde_json`.
fn description(json: &str) -> Option<String> {
    let (_, rest) = json.split_once("\"description\":\"")?;
    let (text, _) = rest.split_once('"')?;
    Some(text.to_string())
}

export_plugin!(WebStatus);
