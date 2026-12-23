//! What the board shows, apart from Hexa so `cargo test` can check it.

/// The tag that marks a starred host.
pub const STAR: &str = "starred";

/// A saved host, as far as the board needs it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub id: u64,
    pub label: String,
    pub address: String,
    pub group: String,
    pub tags: Vec<String>,
}

impl Entry {
    pub fn starred(&self) -> bool {
        self.tags.iter().any(|t| t == STAR)
    }

    /// The host's tags with the star added or taken away.
    pub fn toggled(&self) -> Vec<String> {
        let mut tags = self.tags.clone();
        if self.starred() {
            tags.retain(|t| t != STAR);
        } else {
            tags.push(STAR.into());
        }
        tags
    }
}

/// The hosts that match the search and the group, starred ones first.
/// An empty group is every group.
pub fn shown<'a>(hosts: &'a [Entry], search: &str, group: &str) -> Vec<&'a Entry> {
    let search = search.trim().to_lowercase();
    let mut found: Vec<&Entry> = hosts
        .iter()
        .filter(|h| group.is_empty() || h.group == group)
        .filter(|h| {
            [&h.label, &h.address, &h.group]
                .iter()
                .any(|text| text.to_lowercase().contains(&search))
        })
        .collect();
    found.sort_by_key(|h| (!h.starred(), h.label.to_lowercase()));
    found
}

/// The groups in use, sorted, each once.
pub fn groups(hosts: &[Entry]) -> Vec<&str> {
    let mut names: Vec<&str> = hosts.iter().map(|h| h.group.as_str()).collect();
    names.retain(|n| !n.is_empty());
    names.sort_unstable();
    names.dedup();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host(id: u64, label: &str, group: &str, tags: &[&str]) -> Entry {
        Entry {
            id,
            label: label.into(),
            address: format!("10.0.0.{id}"),
            group: group.into(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
        }
    }

    #[test]
    fn searches_and_puts_starred_hosts_first() {
        let hosts = [
            host(1, "alpha", "lab", &[]),
            host(2, "Web", "prod", &[STAR]),
            host(3, "db", "prod", &["sql"]),
        ];
        let ids = |search, group| -> Vec<u64> {
            shown(&hosts, search, group).iter().map(|h| h.id).collect()
        };
        assert_eq!(ids("", ""), [2, 1, 3]);
        assert_eq!(ids("WEB ", ""), [2]);
        assert_eq!(ids("10.0.0.3", ""), [3]);
        assert_eq!(ids("", "prod"), [2, 3]);
        assert_eq!(groups(&hosts), ["lab", "prod"]);
    }

    #[test]
    fn a_star_keeps_the_other_tags() {
        let db = host(3, "db", "", &["sql"]);
        assert_eq!(db.toggled(), ["sql", STAR]);
        let starred = Entry {
            tags: db.toggled(),
            ..db
        };
        assert_eq!(starred.toggled(), ["sql"]);
    }
}
