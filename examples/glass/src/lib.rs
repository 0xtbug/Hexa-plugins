//! Glass: "Toggle glass window" in the palette makes every Hexa window
//! see-through (Mica on Windows 11, blurred elsewhere) and back. It also
//! ships the "Glass Night" color scheme in `assets/glass.json`, which Hexa
//! lists with its other schemes while the plugin is enabled.

use hexa_plugin_sdk::appearance::{self, Backdrop};
use hexa_plugin_sdk::commands::{self, Command};
use hexa_plugin_sdk::{Plugin, export_plugin, kv};

/// How solid the window stays with glass on.
const OPACITY: f32 = 0.8;

struct Glass;

impl Plugin for Glass {
    fn init() -> Result<(), String> {
        commands::register(&Command {
            id: "toggle".into(),
            title: "Toggle glass window".into(),
            keywords: vec!["transparent".into(), "mica".into(), "blur".into()],
            shortcut: Some("ctrl-alt-g".into()),
        })
    }

    fn run_command(id: String) -> Result<(), String> {
        if id != "toggle" {
            return Err(format!("unknown command {id}"));
        }
        let on = kv::get_str("on").as_deref() != Some("1");
        if on {
            appearance::set_backdrop(Backdrop::Mica, OPACITY)?;
        } else {
            appearance::set_backdrop(Backdrop::Opaque, 1.0)?;
        }
        kv::set_str("on", if on { "1" } else { "0" })
    }
}

export_plugin!(Glass);
