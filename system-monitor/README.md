# System Monitor

Shows how busy the machine you're working on is, in Hexa's status bar:

```
CPU 12% · RAM 3.1/7.7 GB · ↑ 20 KB/s ↓ 1.2 MB/s
```

Click it for a panel with CPU, memory, disk, swap, uptime, load and charts
of the last two minutes.

- **On an SSH session**, the numbers are the server's. Every 2 seconds it
  runs one fixed, read-only command there:
  `cat /proc/stat /proc/meminfo /proc/net/dev /proc/uptime /proc/loadavg; df -kP /`.
  Hexa asks you once per server before it may, and logs each run. The
  server must be Linux; on any other it shows "not available" rather than
  numbers from somewhere else.
- **On any other tab**, the numbers are this PC's.

Permissions: `ui`, `sessions`, `local.stats` and `remote.exec`.

## Develop

```sh
cargo hexa build && cargo test
```

`tests/plugin.rs` runs the plugin against captured `/proc` output in
`tests/fixtures`. `UPDATE_SNAPSHOTS=1 cargo test` rewrites the panel
snapshot after a deliberate change to the panel.
