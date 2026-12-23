# Auto Sudo

When an SSH session shows sudo's prompt,

```
[sudo] password for budi:
```

Auto Sudo asks Hexa to type the password the session logged in with. The
plugin never sees the password: Hexa takes it from your vault, checks that
the line under the cursor is a password prompt for the user you logged in
as, and only then types it.

- It fills each prompt once. If sudo answers "Sorry, try again.", it stops
  for that session until you type the password yourself or sudo finishes.
- It needs a saved login with a password. Sessions that log in with a key,
  or with a password typed on the connection page, are left alone, and the
  panel says why.
- Hexa asks you once per server before the plugin may read its terminal.
- The status bar shows "Auto Sudo: on" or "off"; click it for a panel with
  the switch and how many prompts it filled per session.

Permissions: `ui`, `sessions`, `storage`, `terminal.read` and
`terminal.password`.

## Develop

```sh
cargo hexa build && cargo test
```

`tests/plugin.rs` runs the plugin in Hexa's test harness, which fakes the
terminal, the login and the vault.
