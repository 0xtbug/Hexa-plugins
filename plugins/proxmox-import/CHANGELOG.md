# Changelog

## 1.5.1 (2026-12-24)

- Added this list of changes. The plugin works the same.

## 1.5.0 (2026-12-24)

- First version in Hexa's catalog.
- Moved to plugin API 0.9.

## 1.4.0 (2026-12-13)

- Keeps a group up to date on its own through the Proxmox API, with an API token: when Hexa starts, then every few minutes.
- Asks for two more permissions, `storage` and `network`. It only reaches servers you allow, and their certificate is remembered.

## 1.3.0 (2026-12-12)

- Moved to plugin API 0.6.

## 1.2.0 (2026-12-12)

- Moved to plugin API 0.5.

## 1.1.0 (2026-12-12)

- Moved to plugin API 0.4.

## 1.0.0 (2026-12-12)

- Adds the running VMs and containers of a Proxmox cluster as hosts, from an SSH session to one of its nodes.
- Importing again updates the group and leaves your own changes alone.
