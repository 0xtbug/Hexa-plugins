# File Tools

Adds to the right-click menu of files in the SFTP tab:

- **Edit in VS Code** opens the file. A file from a server is copied to this
  PC, and every save in VS Code sends it back.
- **Compress** makes a `.tar.gz` next to the file or folder, on the server.
- **Copy path** puts the full path on the clipboard.

Editing needs VS Code's `code` command on your PATH. For files on a server,
keep a terminal session to that host open.

Permissions: `ui`, `sessions`, `files`, `programs` (only `code`), `clipboard.write`, `sftp.read`, `sftp.write` and `remote.exec`.
