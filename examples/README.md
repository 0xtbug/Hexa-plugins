# Examples

Small plugins to read when you write your own, in the order to read them.
Each shows one part of the API in one file, with tests. They aren't in
Hexa's catalog.

| Example | Shows |
|---|---|
| [hello-command](hello-command) | A command in the palette, a notification, and storage. Start here. |
| [widget-gallery](widget-gallery) | Every widget, laid out in rows, columns, grids and cards, and what a click or a typed value sends. |
| [server-uptime](server-uptime) | Running a command on the server in front, on a timer, and showing the answer in the status bar. |
| [web-status](web-status) | HTTPS requests to a listed host, and notifications. |
| [own-terminal](own-terminal) | A terminal tab the plugin draws, the base of a new kind of connection. |
| [custom-page](custom-page) | A page of its own in Hexa's list, and another accent color. |

For larger ones, read the [ready-to-use plugins](../plugins):

| To see | Read |
|---|---|
| Panels, charts, stats of this PC | [system-monitor](../plugins/system-monitor) |
| Reading terminals, and the saved password | [auto-sudo](../plugins/auto-sudo) |
| Adding hosts, and servers the user approves | [proxmox-import](../plugins/proxmox-import) |
| Programs on this PC, terminals on a server | [containers](../plugins/containers) |
| SFTP, menu items for files, the clipboard | [file-tools](../plugins/file-tools) |
| Checking and completing typed lines | [careful-typing](../plugins/careful-typing) |
| Tabs, tables, menus, changing hosts, marking text | [host-board](../plugins/host-board) |
| The window's backdrop and color schemes | [glass](../plugins/glass) |
| Hexa's colors, icons and pages | [makeover](../plugins/makeover) |
| Sprites and particles | [cat](../plugins/cat), [snow](../plugins/snow) |

## Try one

```sh
cd examples/hello-command
cargo hexa build && cargo test
cargo hexa dev
```

Then in Hexa open **Plugins → Load from folder (development)…** and pick the
folder. Hexa reloads the plugin after each save.
