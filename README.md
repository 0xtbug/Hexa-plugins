# Hexa plugins

Plugins for [Hexa](https://github.com/0xtbug/Hexa), the SSH client. Each runs
in Hexa's WebAssembly sandbox and can only do what its permissions allow;
Hexa shows them before you install.

- **[`plugins/`](plugins)**: ready to use. Install them from Hexa.
- **[`examples/`](examples)**: small plugins to read when you write your own.

## Ready to use

**Servers**

| Plugin | What it does |
|---|---|
| [System Monitor](plugins/system-monitor) | CPU, memory, network, disk and uptime of the server you're on, or of this PC, in the status bar and a panel. |
| [Auto Sudo](plugins/auto-sudo) | Types your saved login password when sudo asks for it. Hexa types it; the plugin never sees it. |
| [Containers](plugins/containers) | Lists Docker containers on the server or on this PC, and opens a shell in one as a tab. |
| [Proxmox Import](plugins/proxmox-import) | Adds a Proxmox cluster's VMs and containers as hosts, once or on a schedule. |

**Working faster**

| Plugin | What it does |
|---|---|
| [File Tools](plugins/file-tools) | In the SFTP tab: edit a server's file in VS Code, compress, copy the path. |
| [Careful Typing](plugins/careful-typing) | Asks before a command such as `rm -rf` is sent, and completes commands you typed before. |
| [Host Board](plugins/host-board) | Your saved hosts as a searchable table, with stars. Marks errors in terminals. |

**Looks and fun**

| Plugin | What it does |
|---|---|
| [Glass](plugins/glass) | A see-through window and a dark color scheme to match. |
| [Makeover](plugins/makeover) | Warm colors, other icons, and a start page with your hosts as cards. |
| [Cat](plugins/cat) | A pixel cat that wanders along the bottom of the window. |
| [Snow](plugins/snow) | Falling snow. |

### Install one

In Hexa, open **Plugins → Catalog**. Search or pick a category, click a
plugin to read about it, and press **Install**. Hexa shows the permissions it
asks for; allow them and it runs. Turn a plugin off or remove it under
**Installed**.

Newer releases install on their own the next time Hexa starts. One that asks
for more permissions waits for you to approve it.

To install by hand, download the `.hexa-plugin` file from the
[releases](https://github.com/0xtbug/Hexa-plugins/releases) and use
**Install from file**.

Hexa checks what it installs. Every release adds the package's SHA-256 to a
[signed index](https://github.com/0xtbug/Hexa-plugins/releases/tag/catalog)
whose public key is built into Hexa, and a plugin whose files match shows
**Verified**.

## Make your own

```sh
rustup target add wasm32-wasip2
cargo install --git https://github.com/0xtbug/Hexa --branch dev cargo-hexa
cargo hexa new my-plugin
```

Then follow Hexa's
[plugin guide](https://github.com/0xtbug/Hexa/blob/dev/docs/plugins.md): a
first plugin step by step, every call with sample code, testing, and
publishing. The [examples](examples) each show one part of the API.

To get your plugin into the catalog, see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

[Apache-2.0](LICENSE), the same as Hexa.
