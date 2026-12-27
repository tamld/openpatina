//! Text for commands that a person or an agent copies into a shell.

/// The text as one word, whatever is in it. None when no form is safe in every shell of the system:
/// on Windows cmd, PowerShell and Git Bash each read something else into these characters.
pub fn word(text: &str) -> Option<String> {
    let plain = |c: char| c.is_alphanumeric() || "/._-:".contains(c);
    if !text.is_empty() && !text.starts_with('-') && text.chars().all(plain) {
        return Some(text.to_owned());
    }
    if cfg!(windows) {
        let odd = |c: char| "\"$%`!".contains(c) || c.is_control();
        return (!text.contains(odd)).then(|| format!("\"{text}\""));
    }
    Some(format!("'{}'", text.replace('\'', r"'\''")))
}

#[cfg(test)]
mod tests {
    use super::word;

    #[test]
    fn words_stay_words() {
        assert_eq!(word("docs/decisions").unwrap(), "docs/decisions");
        if cfg!(windows) {
            // Git Bash would eat the backslashes of a path without quotes.
            assert_eq!(word(r"C:\Users\me\recall.exe").unwrap(), r#""C:\Users\me\recall.exe""#);
            assert_eq!(word("a%b"), None);
        } else {
            assert_eq!(word("it's $(x)").unwrap(), r"'it'\''s $(x)'");
        }
    }
}
