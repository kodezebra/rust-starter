//! Small, backend-free text helpers (outside the `widgets` feature so their
//! tests run in a plain `cargo test -p shared-ui`).

/// Two letters for a person's name, used as an avatar marker.
/// `??` for names with no letters: a marker, not a guess.
pub fn initials(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let mut out = String::new();
    for word in &words {
        if let Some(ch) = word.chars().find(|c| c.is_alphanumeric()) {
            out.push(ch);
            if out.chars().count() == 2 {
                break;
            }
        }
    }
    if out.chars().count() == 1 {
        // Single word: take its second alphanumeric character.
        if let Some(ch) = name.chars().filter(|c| c.is_alphanumeric()).nth(1) {
            out.push(ch);
        }
    }
    if out.is_empty() {
        "??".to_owned()
    } else {
        out.to_uppercase().chars().take(2).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_come_from_the_name() {
        assert_eq!(initials("Amina Banda"), "AB");
        assert_eq!(initials("Amina"), "AM");
        assert_eq!(initials("  joy   "), "JO");
        assert_eq!(initials(""), "??");
        assert_eq!(initials("李 小龍"), "李小");
    }
}
