//! Text for commands that a person or an agent copies into a shell.

/// The text as one word, whatever is in it. None when no form is safe in every shell of the system:
/// on Windows cmd, PowerShell and Git Bash each read something else into these characters.
pub fn word(text: &str) -> Option<String> {
    let plain = |c: char| c.is_alphanumeric() || "/._-:".contains(c) || (cfg!(windows) && c == '\\');
    if !text.is_empty() && !text.starts_with('-') && text.chars().all(plain) {
        return Some(text.to_owned());
    }
    if cfg!(windows) {
        let odd = |c: char| "\"$%`!".contains(c) || c.is_control();
        return (!text.contains(odd)).then(|| format!("\"{text}\""));
    }
    Some(format!("'{}'", text.replace('\'', r"'\''")))
}
