//! Checks an email address before it is handed to the email service.

/// Whether an address is one plain `name@domain.tld`. Stricter than the email
/// standard, because Azure refuses a whole message over one address it dislikes.
pub fn is_valid(address: &str) -> bool {
    let Some((local, domain)) = address.split_once('@') else {
        return false;
    };
    let local_ok = local.split('.').all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "!#$%&'*+/=?^_`{|}~-".contains(c))
    });
    let labels: Vec<&str> = domain.split('.').collect();
    let domain_ok = labels.len() >= 2
        && labels.last().is_some_and(|label| label.len() >= 2)
        && labels.iter().all(|label| {
            !label.is_empty()
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        });
    local_ok && domain_ok
}

/// The address with invisible characters spelled out, such as `[tab]`, so a
/// reader can see what is wrong with it.
pub fn show_hidden(address: &str) -> String {
    let mut out = String::with_capacity(address.len());
    for c in address.chars() {
        match c {
            '\t' => out.push_str("[tab]"),
            '\n' | '\r' => out.push_str("[line break]"),
            '\u{ad}'
            | '\u{200b}'..='\u{200f}'
            | '\u{202a}'..='\u{202e}'
            | '\u{2060}'
            | '\u{feff}' => out.push_str("[hidden character]"),
            c if c.is_control() => out.push_str("[hidden character]"),
            c if c.is_whitespace() && c != ' ' => out.push_str("[unusual space]"),
            c => out.push(c),
        }
    }
    out
}
