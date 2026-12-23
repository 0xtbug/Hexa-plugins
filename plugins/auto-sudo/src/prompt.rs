//! Recognizing sudo's password prompt and its "wrong password" line.

/// `[sudo] password for <user>:`, with or without a space after the colon.
pub fn is_sudo_prompt(last_line: &str) -> bool {
    let line = last_line.trim_end_matches(['\r', '\n']);
    let line = line.strip_suffix(' ').unwrap_or(line);
    let Some(rest) = line.strip_prefix("[sudo] password for ") else {
        return false;
    };
    let Some(user) = rest.strip_suffix(':') else {
        return false;
    };
    !user.is_empty() && !user.chars().any(char::is_whitespace)
}

/// sudo refused the password and asks again.
pub fn is_retry(text: &str) -> bool {
    text.contains("Sorry, try again.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sudo_prompts() {
        assert!(is_sudo_prompt("[sudo] password for budi: "));
        assert!(is_sudo_prompt("[sudo] password for budi:"));
        assert!(is_sudo_prompt("[sudo] password for deploy-1: \r"));
        assert!(!is_sudo_prompt("Password:"));
        assert!(!is_sudo_prompt("[sudo] password for budi"));
        assert!(!is_sudo_prompt("[sudo] password for : "));
        assert!(!is_sudo_prompt("[sudo] password for two words: "));
        assert!(!is_sudo_prompt("budi@web:~$ "));
        assert!(!is_sudo_prompt("echo [sudo] password for budi: x"));
    }

    #[test]
    fn retries() {
        assert!(is_retry("Sorry, try again.\n[sudo] password for budi: "));
        assert!(!is_retry("sudo: 3 incorrect password attempts"));
    }
}
