//! The one command an import runs on the node.

/// Lists the cluster's guests, then each running guest's interfaces. Perl
/// with JSON::PP is on every Proxmox node (Proxmox is written in it), so it
/// reads the list; `pvesh` failing for one guest (no agent) prints `{}`.
pub const SCRIPT: &str = r#"command -v pvesh >/dev/null 2>&1 || { echo "pvesh not found" >&2; exit 127; }
res=$(pvesh get /cluster/resources --type vm --output-format json) || exit 1
echo "=resources"
echo "$res"
echo "$res" | perl -MJSON::PP -e 'local $/; my $r = decode_json(<STDIN>); for (@$r) { print "$_->{node} $_->{type} $_->{vmid}\n" if ($_->{status} // "") eq "running" }' |
while read -r node type vmid; do
  echo "=$node/$type/$vmid"
  if [ "$type" = qemu ]; then
    pvesh get "/nodes/$node/qemu/$vmid/agent/network-get-interfaces" --output-format json 2>/dev/null || echo "{}"
  else
    pvesh get "/nodes/$node/lxc/$vmid/interfaces" --output-format json 2>/dev/null || echo "[]"
  fi
done
"#;

/// [`SCRIPT`] as one command for the login shell: `sh -c '<script>'`.
pub fn command() -> String {
    format!("sh -c '{}'", SCRIPT.replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_quotes_the_script() {
        let command = command();
        assert!(command.starts_with("sh -c '"));
        assert!(command.ends_with('\''));
        assert!(command.contains(r"perl -MJSON::PP -e '\''local"));
    }
}
