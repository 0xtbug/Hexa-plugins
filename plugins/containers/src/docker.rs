//! Docker's command lines and what they print.

/// Prints one container a line: id, name, image and status, with tabs.
pub const LIST: [&str; 3] = [
    "ps",
    "--format",
    "{{.ID}}\t{{.Names}}\t{{.Image}}\t{{.Status}}",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Container {
    pub id: String,
    pub name: String,
    pub image: String,
    pub status: String,
}

/// The list as one command line for a server's shell.
pub fn list_command() -> String {
    format!("docker {} {} '{}'", LIST[0], LIST[1], LIST[2])
}

/// Bash if the image has it, or else sh. `id` came from [`parse`], so it is
/// safe on a command line.
pub fn shell(id: &str) -> Vec<String> {
    let start = "command -v bash >/dev/null && exec bash || exec sh";
    ["exec", "-it", id, "sh", "-c", start]
        .map(String::from)
        .to_vec()
}

pub fn shell_command(id: &str) -> String {
    let args = shell(id);
    let (script, plain) = args.split_last().expect("shell gives arguments");
    format!("docker {} '{script}'", plain.join(" "))
}

/// Lines that aren't a container, such as a login banner, are skipped.
pub fn parse(output: &str) -> Vec<Container> {
    output.lines().filter_map(line).collect()
}

fn line(line: &str) -> Option<Container> {
    let mut parts = line.trim_end().split('\t');
    let id = parts.next()?;
    let hex = !id.is_empty() && id.bytes().all(|b| b.is_ascii_hexdigit());
    Some(Container {
        id: hex.then(|| id.to_string())?,
        name: parts.next()?.into(),
        image: parts.next()?.into(),
        status: parts.next()?.into(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_list_and_skips_the_rest() {
        let output = "Welcome!\nab12\tweb\tnginx:1\tUp 3 days\n$(rm)\tx\ty\tz\n";
        let found = parse(output);
        assert_eq!(found.len(), 1);
        assert_eq!(
            (found[0].id.as_str(), found[0].name.as_str()),
            ("ab12", "web")
        );
    }

    #[test]
    fn the_shell_line_is_quoted() {
        let line = shell_command("ab12");
        assert!(
            line.starts_with("docker exec -it ab12 sh -c 'command"),
            "{line}"
        );
        assert!(line.ends_with("exec sh'"), "{line}");
    }
}
