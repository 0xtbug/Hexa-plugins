//! Names and command lines for files.

/// `text` as one word for a POSIX shell.
pub fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

/// The folder and name of a path on a server.
pub fn split(path: &str) -> (&str, &str) {
    match path.trim_end_matches('/').rsplit_once('/') {
        Some(("", name)) => ("/", name),
        Some(parts) => parts,
        None => (".", path),
    }
}

/// Packs files of one folder into an archive beside them.
pub fn compress(paths: &[&str]) -> Option<String> {
    let (folder, first) = split(paths.first()?);
    let archive = if paths.len() == 1 { first } else { "files" };
    let names: Vec<String> = paths.iter().map(|p| quote(split(p).1)).collect();
    Some(format!(
        "cd {} && tar -czf {} -- {}",
        quote(folder),
        quote(&format!("{archive}.tar.gz")),
        names.join(" ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn odd_names_stay_one_word() {
        assert_eq!(
            compress(&["/srv/it's $HOME"]).unwrap(),
            r"cd '/srv' && tar -czf 'it'\''s $HOME.tar.gz' -- 'it'\''s $HOME'"
        );
        assert_eq!(
            compress(&["/a", "/b/"]).unwrap(),
            "cd '/' && tar -czf 'files.tar.gz' -- 'a' 'b'"
        );
        assert_eq!(compress(&[]), None);
    }
}
