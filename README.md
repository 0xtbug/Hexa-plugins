# Hexa plugins

Plugins for [Hexa](https://github.com/0xtbug/Hexa), the SSH client. Each runs
in Hexa's WebAssembly sandbox and can only do what its permissions allow;
Hexa shows them before you install.

| Plugin | What it does |
|---|---|
| [System Monitor](system-monitor) | CPU, memory, network, disk and uptime of the server you're on, or of this PC, in the status bar and a panel. |
| [Auto Sudo](auto-sudo) | Types your saved login password when sudo asks for it on an SSH session. Hexa types it; the plugin never sees it. |
| [Proxmox Import](proxmox-import) | Adds a Proxmox cluster's VMs and containers as hosts, from an SSH session to one of its nodes or from the Proxmox API on a schedule. |
| [Example: Hello Command](examples/hello-command) | A palette command that counts its runs. The smallest plugin to read. |
| [Example: Glass](examples/glass) | A palette command that turns a see-through (Mica or blurred) window on and off, and a "Glass Night" color scheme. Shows `appearance` and `themes`. |
| [Example: Snow Cat](examples/snow-cat) | Falling snow and a pixel cat, drawn as window decorations. |

## Install one

In Hexa, open **Plugins**: the catalog lists every plugin here, with
**Install** and, once a newer release is out, **Update**. Read the
permissions it asks for, then allow them.

Each release's package is also attached to its
[release](https://github.com/0xtbug/Hexa-plugins/releases); a file
installed with **Install from file** is checked the same way.

Hexa checks what it installs: every release adds the package's SHA-256 to
`index.json` on the [`catalog`](https://github.com/0xtbug/Hexa-plugins/releases/tag/catalog)
release, signed with the catalog's key, whose public half is built into
Hexa. A plugin whose files match shows **Verified**.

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
pushing a tag `<folder>-v<version>`, such as `system-monitor-v1.0.0`; the
release workflow tests and packs it, attaches the package, and signs it
into the catalog index with the `HEXA_CATALOG_KEY` secret (`cargo hexa
keygen` makes that key). An older version never replaces a newer one in the
index. Plugins kept in their own repository aren't in the signed index yet.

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
