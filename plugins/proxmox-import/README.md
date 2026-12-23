# Proxmox Import

Adds the VMs and containers of a Proxmox cluster to Hexa as hosts, from an
SSH session to any of its nodes, or from the Proxmox API on a schedule.

1. Open an SSH session to a Proxmox node.
2. Open the plugin's panel and click **Import from this server**.

Hexa asks once before the plugin may run a command on that server. The
plugin then runs one read-only script there: `pvesh get /cluster/resources`,
then each running guest's network interfaces (from the QEMU guest agent,
or the container's own). It adds every running guest with an IPv4 address
to the group **Proxmox: &lt;session name&gt;**, connecting through the node
you imported from, and tagged `proxmox`, its node and its Proxmox tags.

- Import again to update the group: new guests are added, changed ones
  updated, and guests that are gone or stopped removed. Hosts you added to
  the group yourself, or moved out of it, are left alone, and so are your
  changes to a host's identity, color and other settings.
- Set the username and identity once on the group, as for any group.
- Guests left out are listed in the panel with the reason: stopped, or no
  address (the VM has no running guest agent).
- The vault must be unlocked, since host names and addresses are kept
  encrypted.

## From the Proxmox API, on a schedule

The plugin can also keep a group up to date on its own, without an SSH
session, through the Proxmox API.

1. In Proxmox, make an API token (Datacenter → Permissions → API Tokens),
   for example `hexa@pve!import`, and give it read access: the
   `PVEAuditor` role on `/` lists the guests. Addresses of VMs come from
   the QEMU guest agent, which needs `VM.Monitor` (Proxmox VE 8) or
   `VM.GuestAgent.Audit` (Proxmox VE 9) as well; without it, VMs are
   listed as having no address and containers still work.
2. In the plugin's panel, under **Proxmox API**, fill in the address (such
   as `192.168.1.10`; port 8006 is assumed), the token ID, its secret and
   how often to sync, then click **Save and sync**.
3. Hexa asks once whether the plugin may connect to that server, showing
   the certificate's SHA-256 fingerprint. Compare it with the node's
   **System → Certificates** and allow it. Proxmox's own self-signed
   certificate is fine: Hexa remembers its key and refuses the server if
   the key changes.

The guests go into the group **Proxmox: &lt;address&gt;** and connect
directly (your PC must reach their addresses). The plugin syncs when Hexa
starts and then every few minutes; **Sync now** syncs at once and
**Forget these settings** removes the token. The settings are kept in the
plugin's storage, sealed with the vault key, so syncing pauses while the
vault is locked. Remove the server on Hexa's Plugins page (under
**Reaches**) to stop the plugin reaching it.

Permissions: `ui`, `sessions`, `remote.exec`, `hosts.write`, `storage`
and `network` (with `network-ask`: only servers you allow).

## Develop

```sh
cargo hexa build && cargo test
```

`tests/fixtures/pvesh-cluster.txt` is what the script prints on a cluster
with a VM with the agent, one without, a container and a stopped VM.
