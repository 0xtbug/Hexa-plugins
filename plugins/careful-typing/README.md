# Careful Typing

Asks before a dangerous command is sent, and completes commands you typed
before.

- Enter `rm -rf /var/www`, for example, and Hexa asks first. Say no and the
  line stays, for you to change.
- As you type, the newest command that starts the same way shows dimmed
  after the cursor; take it with `→` or `End`.

Hexa asks once per server before the plugin may see what you type. Passwords
typed at a prompt aren't shown on screen, so the plugin never sees them.

It catches slips. It isn't a security barrier: a script or a snippet that
runs the same command isn't checked.

Permissions: `ui`, `sessions`, `storage` (your past commands, encrypted with the vault) and `terminal.intercept`.
