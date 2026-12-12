# Hexa plugins

Plugins for [Hexa](https://github.com/0xtbug/Hexa), the SSH client. Each runs
in Hexa's WebAssembly sandbox and can only do what its permissions allow;
Hexa shows them before you install.

| Plugin | What it does |
|---|---|
| [System Monitor](system-monitor) | CPU, memory, network, disk and uptime of the server you're on, or of this PC, in the status bar and a panel. |
| [Auto Sudo](auto-sudo) | Types your saved login password when sudo asks for it on an SSH session. Hexa types it; the plugin never sees it. |
| [Proxmox Import](proxmox-import) | Adds a Proxmox cluster's VMs and containers as hosts, from an SSH session to one of its nodes. |
| [Example: Hello Command](examples/hello-command) | A palette command that counts its runs. The smallest plugin to read. |
| [Example: Glass](examples/glass) | A palette command that turns a see-through (Mica or blurred) window on and off, and a "Glass Night" color scheme. Shows `appearance` and `themes`. |
| [Example: Snow Cat](examples/snow-cat) | Falling snow and a pixel cat, drawn as window decorations. |

## Install one

1. Download the `.hexa-plugin` file from the plugin's latest
   [release](https://github.com/0xtbug/Hexa-plugins/releases).
2. In Hexa, open **Plugins → Install from file** and pick it.
3. Read the permissions it asks for, then allow them.

## Add yours

Make a plugin with `cargo hexa new` (see Hexa's
[plugin guide](https://github.com/0xtbug/Hexa/blob/dev/docs/plugins.md)),
then open a pull request that either:

- adds its folder here, with tests, and an entry with a `path` in
  [`catalog.toml`](catalog.toml); or
- adds an entry with your repository and a release tag, if you'd rather
  keep the code in your own repository.

Every pull request builds and tests each plugin in the catalog, with no
secrets and read-only access. A maintainer publishes a plugin kept here by
pushing a tag `<folder>-v<version>`, such as `system-monitor-v1.0.0`.

## Work on these plugins

```sh
rustup target add wasm32-wasip2
cargo install --git https://github.com/0xtbug/Hexa --branch dev cargo-hexa
cd system-monitor
cargo hexa build && cargo test
cargo hexa dev   # rebuild on save; load the folder in Hexa's development mode
```

To build against a local Hexa checkout, copy
[`.cargo/config.toml.example`](.cargo/config.toml.example) to
`.cargo/config.toml` and fix the paths.
