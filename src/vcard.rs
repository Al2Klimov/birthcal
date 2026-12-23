use std::collections::HashMap;

pub(crate) type Contact = HashMap<String, String>;

/// Parses vCards, keeping the first value of each property (names upper-cased,
/// groups and parameters stripped).
pub(crate) fn parse(data: &str) -> Vec<Contact> {
    let mut lines: Vec<String> = Vec::new();

    for raw in data.lines() {
        match raw.strip_prefix([' ', '\t']) {
            Some(rest) if !lines.is_empty() => lines.last_mut().unwrap().push_str(rest),
            _ => lines.push(raw.to_string()),
        }
    }

    let mut contacts = Vec::new();
    let mut current: Option<Contact> = None;

    for line in lines {
        let (key, value) = match line.split_once(':') {
            None => continue,
            Some(kv) => kv,
        };

        let name = key.split(';').next().unwrap_or("");
        let name = name.rsplit('.').next().unwrap_or("").to_ascii_uppercase();

        match name.as_str() {
            "BEGIN" if value.eq_ignore_ascii_case("VCARD") => current = Some(Contact::new()),
            "END" if value.eq_ignore_ascii_case("VCARD") => {
                if let Some(contact) = current.take() {
                    contacts.push(contact);
                }
            }
            _ => {
                if let Some(contact) = current.as_mut() {
                    contact.entry(name).or_insert_with(|| value.to_string());
                }
            }
        }
    }

    contacts
}
