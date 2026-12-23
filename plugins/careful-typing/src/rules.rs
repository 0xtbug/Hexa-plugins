//! Which commands deserve a question, and what completes a line.

/// Commands kept for completing, the newest first.
pub const HISTORY_MAX: usize = 200;

/// Why `line` needs a second look, if it does.
pub fn danger(line: &str) -> Option<&'static str> {
    line.split(['|', ';', '&']).find_map(one)
}

fn one(command: &str) -> Option<&'static str> {
    let mut words = command.split_whitespace().peekable();
    while words.next_if(|w| *w == "sudo" || w.contains('=')).is_some() {}
    let name = words.next()?.rsplit('/').next()?;
    let rest: Vec<&str> = words.collect();
    let flag = |c: char, long: &str| {
        rest.iter()
            .any(|w| *w == long || (w.starts_with('-') && !w.starts_with("--") && w.contains(c)))
    };
    match name {
        "rm" if flag('r', "--recursive") || flag('R', "--recursive") => {
            Some("This deletes folders and everything in them.")
        }
        "dd" if rest.iter().any(|w| w.starts_with("of=/dev/")) => Some("This overwrites a disk."),
        "shutdown" | "reboot" | "poweroff" | "halt" => Some("This turns the server off."),
        _ if name.starts_with("mkfs") => Some("This erases a file system."),
        "git" if rest.first() == Some(&"push") && flag('f', "--force") => {
            Some("This replaces the history others have.")
        }
        _ => None,
    }
}

/// What is left to type of the newest earlier command starting with `typed`.
pub fn completion<'a>(history: &'a [String], typed: &str) -> Option<&'a str> {
    if typed.trim().is_empty() {
        return None;
    }
    let rest = |line: &'a String| line.strip_prefix(typed);
    history
        .iter()
        .filter_map(rest)
        .find(|rest| !rest.is_empty())
}

/// Puts `line` first. Lines that may hold a secret aren't kept.
pub fn remember(history: &mut Vec<String>, line: &str) -> bool {
    let line = line.trim();
    let lower = line.to_lowercase();
    let secret = ["pass", "token", "secret", "key="]
        .iter()
        .any(|w| lower.contains(w));
    if line.is_empty() || secret || history.first().is_some_and(|l| l == line) {
        return false;
    }
    history.retain(|l| l != line);
    history.insert(0, line.to_string());
    history.truncate(HISTORY_MAX);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dangerous_commands_are_found_anywhere_in_the_line() {
        for line in [
            "rm -rf /srv",
            "cd / && sudo rm -fr .",
            "/bin/rm --recursive x",
            "dd if=x of=/dev/sda",
            "sudo reboot",
            "mkfs.ext4 /dev/sdb1",
            "git push -f",
        ] {
            assert!(danger(line).is_some(), "{line}");
        }
        for line in [
            "rm a.txt",
            "ls -r",
            "git push",
            "echo rm",
            "dd if=a of=b",
            "",
        ] {
            assert!(danger(line).is_none(), "{line}");
        }
    }

    #[test]
    fn the_newest_match_completes() {
        let mut history = Vec::new();
        assert!(remember(&mut history, "systemctl status nginx"));
        assert!(remember(&mut history, "systemctl restart nginx"));
        assert!(!remember(&mut history, "export TOKEN=1"));
        assert_eq!(completion(&history, "systemctl "), Some("restart nginx"));
        assert_eq!(completion(&history, "systemctl s"), Some("tatus nginx"));
        assert_eq!(completion(&history, ""), None);
        assert_eq!(completion(&history, "systemctl restart nginx"), None);
    }
}
