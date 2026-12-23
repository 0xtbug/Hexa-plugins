//! Snow: falls over the window. Hexa draws and moves the flakes, so after
//! `init` this plugin has nothing left to do.

use hexa_plugin_sdk::decorations::start_particles;
use hexa_plugin_sdk::types::Particles;
use hexa_plugin_sdk::{Plugin, export_plugin};

struct Snow;

impl Plugin for Snow {
    fn init() -> Result<(), String> {
        start_particles(Particles {
            count: 140,
            min_speed: 18.0,
            max_speed: 55.0,
            drift: 18.0,
            min_size: 2.0,
            max_size: 4.0,
            color: 0xffffffcc,
        });
        Ok(())
    }
}

export_plugin!(Snow);
