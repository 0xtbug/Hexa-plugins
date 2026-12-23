//! Reading the import script's output: the cluster's guests and the
//! address to reach each one at.

use std::collections::HashMap;
use std::net::Ipv4Addr;

use hexa_plugin_sdk::hosts::Entry;
use serde_json::Value;

/// A VM (`qemu`) or container (`lxc`) of the cluster.
#[derive(Clone, Debug, PartialEq)]
pub struct Guest {
    pub node: String,
    /// `qemu` or `lxc`.
    pub kind: String,
    pub vmid: u32,
    pub name: String,
    pub status: String,
    pub tags: Vec<String>,
    /// The first usable IPv4, for running guests that report one.
    pub address: Option<String>,
}

impl Guest {
    /// `<node>/<type>/<vmid>`, stable for as long as the guest exists.
    pub fn key(&self) -> String {
        format!("{}/{}/{}", self.node, self.kind, self.vmid)
    }

    fn label(&self) -> String {
        if self.name.is_empty() {
            self.vmid.to_string()
        } else {
            self.name.clone()
        }
    }
}

/// The script's output: `=resources` and the cluster's guests as JSON, then
/// `=<node>/<type>/<vmid>` and each running guest's interfaces.
pub fn parse(stdout: &str) -> Result<Vec<Guest>, String> {
    let mut sections: HashMap<String, String> = HashMap::new();
    let mut current: Option<String> = None;
    for line in stdout.lines() {
        if let Some(name) = line.strip_prefix('=') {
            current = Some(name.trim().to_string());
            sections.entry(name.trim().to_string()).or_default();
        } else if let Some(name) = &current {
            let text = sections.entry(name.clone()).or_default();
            text.push_str(line);
            text.push('\n');
        }
    }
    let resources = sections
        .get("resources")
        .ok_or("unexpected output from the node (no cluster resources)")?;
    let list: Vec<Value> = serde_json::from_str(resources)
        .map_err(|err| format!("couldn't read pvesh's output: {err}"))?;
    Ok(guests_from(&list, |key| {
        sections.get(key).and_then(|j| first_ipv4(j))
    }))
}

/// The guests in `/cluster/resources`, each running one with the address
/// `address_of(<node>/<type>/<vmid>)` finds.
pub fn guests_from(list: &[Value], address_of: impl Fn(&str) -> Option<String>) -> Vec<Guest> {
    let mut guests = Vec::new();
    for item in list {
        let text = |key: &str| {
            item.get(key)
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string()
        };
        let kind = text("type");
        let Some(vmid) = item.get("vmid").and_then(Value::as_u64) else {
            continue;
        };
        if kind != "qemu" && kind != "lxc" {
            continue;
        }
        let mut guest = Guest {
            node: text("node"),
            kind,
            vmid: u32::try_from(vmid).unwrap_or(u32::MAX),
            name: text("name"),
            status: text("status"),
            tags: text("tags")
                .split([';', ','])
                .map(str::trim)
                .filter(|t| !t.is_empty())
                .map(String::from)
                .collect(),
            address: None,
        };
        if guest.status == "running" {
            guest.address = address_of(&guest.key());
        }
        guests.push(guest);
    }
    guests
}

/// The first IPv4 in a guest's interfaces, from the QEMU agent
/// (`ip-address`) or a container (`inet`), skipping loopback and
/// link-local.
pub fn first_ipv4(interfaces_json: &str) -> Option<String> {
    let value: Value = serde_json::from_str(interfaces_json).ok()?;
    let mut found = None;
    walk(&value, &mut found);
    found
}

fn walk(value: &Value, found: &mut Option<String>) {
    if found.is_some() {
        return;
    }
    match value {
        Value::Object(map) => {
            for (key, item) in map {
                if let ("ip-address" | "inet", Value::String(text)) = (key.as_str(), item) {
                    let ip = text.split('/').next().unwrap_or("");
                    if let Ok(addr) = ip.parse::<Ipv4Addr>()
                        && !addr.is_loopback()
                        && !addr.is_link_local()
                    {
                        *found = Some(addr.to_string());
                        return;
                    }
                }
                walk(item, found);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| walk(item, found)),
        _ => {}
    }
}

/// The hosts to keep, and the guests left out with the reason.
pub fn entries(guests: &[Guest]) -> (Vec<Entry>, Vec<(String, String)>) {
    let mut entries = Vec::new();
    let mut skipped = Vec::new();
    for guest in guests {
        if guest.status != "running" {
            skipped.push((guest.label(), "stopped".to_string()));
            continue;
        }
        let Some(address) = &guest.address else {
            skipped.push((
                guest.label(),
                "no address (is the guest agent running?)".to_string(),
            ));
            continue;
        };
        let mut tags = vec!["proxmox".to_string(), guest.node.clone()];
        tags.extend(guest.tags.iter().cloned());
        entries.push(Entry {
            key: guest.key(),
            label: guest.label(),
            address: address.clone(),
            port: 22,
            username: None,
            tags,
        });
    }
    (entries, skipped)
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../tests/fixtures/pvesh-cluster.txt");

    #[test]
    fn parses_every_guest_with_its_address() {
        let guests = parse(FIXTURE).unwrap();
        let seen: Vec<(&str, &str, u32, &str, Option<&str>)> = guests
            .iter()
            .map(|g| {
                (
                    g.node.as_str(),
                    g.kind.as_str(),
                    g.vmid,
                    g.status.as_str(),
                    g.address.as_deref(),
                )
            })
            .collect();
        assert_eq!(
            seen,
            vec![
                ("pve", "qemu", 100, "running", Some("10.0.0.11")),
                ("pve", "qemu", 101, "running", None),
                ("pve2", "qemu", 102, "stopped", None),
                ("pve2", "lxc", 200, "running", Some("10.0.0.21")),
            ]
        );
        assert_eq!(guests[0].name, "web");
        assert_eq!(guests[0].tags, vec!["prod", "web"]);
        assert!(guests[1].tags.is_empty());
    }

    #[test]
    fn rejects_other_output() {
        assert!(parse("").is_err());
        assert!(
            parse("=resources\nnot json\n")
                .unwrap_err()
                .contains("pvesh")
        );
    }

    #[test]
    fn first_ipv4_cases() {
        assert_eq!(
            first_ipv4(r#"[{"inet":"127.0.0.1/8"},{"inet":"192.168.1.5/24"}]"#).as_deref(),
            Some("192.168.1.5")
        );
        assert_eq!(
            first_ipv4(
                r#"{"result":[{"ip-addresses":[{"ip-address":"169.254.1.1","ip-address-type":"ipv4"},{"ip-address":"fd00::1","ip-address-type":"ipv6"}]}]}"#
            ),
            None
        );
        assert_eq!(first_ipv4("{}"), None);
        assert_eq!(first_ipv4("garbage"), None);
    }

    #[test]
    fn entries_and_skipped() {
        let (entries, skipped) = entries(&parse(FIXTURE).unwrap());
        let keys: Vec<&str> = entries.iter().map(|e| e.key.as_str()).collect();
        assert_eq!(keys, vec!["pve/qemu/100", "pve2/lxc/200"]);
        let web = &entries[0];
        assert_eq!(
            (web.label.as_str(), web.address.as_str(), web.port),
            ("web", "10.0.0.11", 22)
        );
        assert_eq!(web.username, None);
        assert_eq!(web.tags, vec!["proxmox", "pve", "prod", "web"]);
        assert_eq!(
            skipped,
            vec![
                (
                    "db".to_string(),
                    "no address (is the guest agent running?)".to_string()
                ),
                ("old".to_string(), "stopped".to_string()),
            ]
        );
    }
}
