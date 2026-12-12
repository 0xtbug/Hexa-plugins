# Proxmox Import

Adds the VMs and containers of a Proxmox cluster to Hexa as hosts, from an
SSH session to any of its nodes.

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

Permissions: `ui`, `sessions`, `remote.exec` and `hosts.write`.

## Develop

```sh
cargo hexa build && cargo test
```

`tests/fixtures/pvesh-cluster.txt` is what the script prints on a cluster
with a VM with the agent, one without, a container and a stopped VM.
