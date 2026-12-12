//! The Proxmox API mode: where the cluster is, the token to reach it with,
//! and the requests a sync makes. Plain functions, tested without Hexa.

use serde_json::{Value, json};

use crate::parse::{Guest, first_ipv4, guests_from};

/// Proxmox's API port, used when the address has none.
pub const DEFAULT_PORT: u16 = 8006;

/// The API settings, kept in the plugin's storage (sealed with the vault
/// key).
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// `host:port`.
    pub address: String,
    /// `user@realm!name`.
    pub token_id: String,
    pub secret: String,
    /// Minutes between syncs; 0 syncs only when asked.
    pub minutes: u32,
}

impl Config {
    /// Checks what the user typed in the panel.
    pub fn new(
        address: &str,
        token_id: &str,
        secret: &str,
        minutes: &str,
    ) -> Result<Config, String> {
        let address = normalize_address(address)?;
        let token_id = token_id.trim();
        let (user, name) = token_id.split_once('!').unwrap_or_default();
        if !user.contains('@') || name.is_empty() || token_id.contains(char::is_whitespace) {
            return Err("the token ID looks like user@realm!name, such as hexa@pve!import".into());
        }
        let secret = secret.trim();
        if secret.is_empty() {
            return Err("paste the token's secret".into());
        }
        let minutes = match minutes.trim() {
            "" => 0,
            m => m
                .parse::<u32>()
                .ok()
                .filter(|m| *m <= 24 * 60)
                .ok_or("minutes is a whole number from 0 to 1440")?,
        };
        Ok(Config {
            address,
            token_id: token_id.to_string(),
            secret: secret.to_string(),
            minutes,
        })
    }

    pub fn to_json(&self) -> String {
        json!({
            "address": self.address,
            "token_id": self.token_id,
            "secret": self.secret,
            "minutes": self.minutes,
        })
        .to_string()
    }

    pub fn from_json(text: &str) -> Option<Config> {
        let v: Value = serde_json::from_str(text).ok()?;
        Some(Config {
            address: v.get("address")?.as_str()?.to_string(),
            token_id: v.get("token_id")?.as_str()?.to_string(),
            secret: v.get("secret")?.as_str()?.to_string(),
            minutes: u32::try_from(v.get("minutes")?.as_u64()?).ok()?,
        })
    }
}

/// `host:port` from what the user typed: a host, `host:port`, or the URL
/// of Proxmox's web page.
pub fn normalize_address(input: &str) -> Result<String, String> {
    let bad = || format!("{input:?} isn't an address such as 192.168.1.10 or pve.lan:8006");
    let text = input.trim();
    if text.starts_with("http://") {
        return Err("Proxmox's API is https://".into());
    }
    let text = text.strip_prefix("https://").unwrap_or(text);
    let authority = text.split(['/', '?', '#']).next().unwrap_or_default();
    let (host, port) = if let Some(rest) = authority.strip_prefix('[') {
        let (v6, after) = rest.split_once(']').ok_or_else(bad)?;
        v6.parse::<std::net::Ipv6Addr>().map_err(|_| bad())?;
        (format!("[{v6}]"), after.strip_prefix(':'))
    } else {
        match authority.split_once(':') {
            Some((host, port)) => (host.to_ascii_lowercase(), Some(port)),
            None => (authority.to_ascii_lowercase(), None),
        }
    };
    let host_ok = host.starts_with('[')
        || (!host.is_empty()
            && host
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-'));
    if !host_ok {
        return Err(bad());
    }
    let port = match port {
        None => DEFAULT_PORT,
        Some(p) => p.parse::<u16>().ok().filter(|p| *p > 0).ok_or_else(bad)?,
    };
    Ok(format!("{host}:{port}"))
}

pub fn auth_header(c: &Config) -> (String, String) {
    (
        "Authorization".to_string(),
        format!("PVEAPIToken={}={}", c.token_id, c.secret),
    )
}

pub fn resources_url(c: &Config) -> String {
    format!("https://{}/api2/json/cluster/resources?type=vm", c.address)
}

/// Where a running guest's addresses are: the QEMU guest agent, or the
/// container's own interfaces.
pub fn interfaces_url(c: &Config, guest: &Guest) -> String {
    let path = if guest.kind == "qemu" {
        "agent/network-get-interfaces"
    } else {
        "interfaces"
    };
    format!(
        "https://{}/api2/json/nodes/{}/{}/{}/{path}",
        c.address, guest.node, guest.kind, guest.vmid
    )
}

/// The guests in a `/cluster/resources` answer, without addresses yet.
pub fn guests_from_api(body: &str) -> Result<Vec<Guest>, String> {
    let value: Value = serde_json::from_str(body)
        .map_err(|_| "Proxmox's answer isn't JSON (is that the API address?)".to_string())?;
    let list = value
        .get("data")
        .and_then(Value::as_array)
        .ok_or("Proxmox's answer has no guest list")?;
    Ok(guests_from(list, |_| None))
}

/// The first usable IPv4 in an interfaces answer.
pub fn address_from_api(body: &str) -> Option<String> {
    let value: Value = serde_json::from_str(body).ok()?;
    first_ipv4(&value.get("data")?.to_string())
}

/// Why a request failed, from its status.
pub fn status_error(status: u16) -> String {
    match status {
        401 => "Proxmox refused the API token: check its ID and secret".into(),
        403 => "the API token lacks a permission (see the plugin's README)".into(),
        _ => format!("Proxmox answered {status}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::entries;

    fn config() -> Config {
        Config {
            address: "192.168.1.10:8006".into(),
            token_id: "hexa@pve!import".into(),
            secret: "1234-abcd".into(),
            minutes: 15,
        }
    }

    #[test]
    fn addresses_get_the_api_port() {
        for (input, want) in [
            ("192.168.1.10", "192.168.1.10:8006"),
            (" 192.168.1.10:8443 ", "192.168.1.10:8443"),
            ("https://PVE.lan:8006/", "pve.lan:8006"),
            ("https://pve.lan/#v1:0:18", "pve.lan:8006"),
            ("[fd00::1]", "[fd00::1]:8006"),
            ("[fd00::1]:8006", "[fd00::1]:8006"),
        ] {
            assert_eq!(normalize_address(input).as_deref(), Ok(want), "{input}");
        }
        for bad in [
            "",
            "   ",
            "http://pve.lan",
            "pve lan",
            "pve.lan:x",
            "user@pve.lan",
        ] {
            assert!(normalize_address(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn config_round_trips_and_checks_its_fields() {
        let c = config();
        assert_eq!(Config::from_json(&c.to_json()), Some(c.clone()));
        assert_eq!(Config::from_json("not json"), None);
        assert!(Config::new("pve", "hexa@pve!import", "s", "15").is_ok());
        assert_eq!(
            Config::new("pve", "hexa@pve!import", "s", "")
                .unwrap()
                .minutes,
            0
        );
        for (address, token, secret, minutes, why) in [
            ("", "hexa@pve!import", "s", "15", "address"),
            ("pve", "hexa", "s", "15", "user@realm!name"),
            ("pve", "hexa@pve!import", "", "15", "secret"),
            ("pve", "hexa@pve!import", "s", "abc", "minutes"),
            ("pve", "hexa@pve!import", "s", "100000", "minutes"),
        ] {
            let err = Config::new(address, token, secret, minutes).unwrap_err();
            assert!(err.contains(why), "{err}");
        }
    }

    #[test]
    fn requests_carry_the_token() {
        let c = config();
        assert_eq!(
            resources_url(&c),
            "https://192.168.1.10:8006/api2/json/cluster/resources?type=vm"
        );
        assert_eq!(
            auth_header(&c),
            (
                "Authorization".to_string(),
                "PVEAPIToken=hexa@pve!import=1234-abcd".to_string()
            )
        );
        let guest = |kind: &str| Guest {
            node: "pve".into(),
            kind: kind.into(),
            vmid: 100,
            name: "web".into(),
            status: "running".into(),
            tags: Vec::new(),
            address: None,
        };
        assert_eq!(
            interfaces_url(&c, &guest("qemu")),
            "https://192.168.1.10:8006/api2/json/nodes/pve/qemu/100/agent/network-get-interfaces"
        );
        assert_eq!(
            interfaces_url(&c, &guest("lxc")),
            "https://192.168.1.10:8006/api2/json/nodes/pve/lxc/100/interfaces"
        );
    }

    #[test]
    fn reads_the_api_answers() {
        let resources = r#"{"data":[
            {"type":"qemu","vmid":100,"node":"pve","name":"web","status":"running","tags":"prod"},
            {"type":"lxc","vmid":200,"node":"pve","name":"dns","status":"running"},
            {"type":"storage","id":"local"}]}"#;
        let guests = guests_from_api(resources).unwrap();
        assert_eq!(guests.len(), 2);
        assert!(guests.iter().all(|g| g.address.is_none()));
        assert!(guests_from_api(r#"{"errors":"x"}"#).is_err());
        assert!(guests_from_api("<html>").is_err());

        let qemu = r#"{"data":{"result":[{"ip-addresses":[{"ip-address":"10.0.0.11","ip-address-type":"ipv4"}]}]}}"#;
        let lxc = r#"{"data":[{"name":"eth0","inet":"10.0.0.21/24"}]}"#;
        assert_eq!(address_from_api(qemu).as_deref(), Some("10.0.0.11"));
        assert_eq!(address_from_api(lxc).as_deref(), Some("10.0.0.21"));
        assert_eq!(address_from_api(r#"{"data":null}"#), None);
    }

    #[test]
    fn says_why_proxmox_refused() {
        assert!(status_error(401).contains("token"));
        assert!(status_error(403).contains("permission"));
        assert!(status_error(500).contains("500"));
    }

    #[test]
    fn hosts_connect_directly() {
        let mut guests = guests_from_api(
            r#"{"data":[{"type":"qemu","vmid":100,"node":"pve","name":"web","status":"running"}]}"#,
        )
        .unwrap();
        guests[0].address = Some("10.0.0.11".into());
        let (hosts, skipped) = entries(&guests);
        assert_eq!(hosts.len(), 1);
        assert_eq!(hosts[0].address, "10.0.0.11");
        assert!(skipped.is_empty());
    }
}
