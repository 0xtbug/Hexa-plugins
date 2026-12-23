# Containers

Lists the Docker containers of the server you're on, or of this PC, and
opens a shell in one as a terminal tab.

1. For a server's containers, open an SSH session to it and run
   **Containers: Containers on this server** from the palette (`Ctrl+K`,
   `⌘K` on macOS). For your own, run **Containers: Containers on this PC**.
2. Click a running container: its shell opens in a new tab.

On a server it runs `docker ps` and `docker exec -it` as the user you're
logged in as; Hexa asks once per server. On this PC it runs your own
`docker`, which Hexa also asks about first.

Permissions: `ui`, `commands`, `sessions`, `terminals`, `programs` (only `docker`) and `remote.exec`.
