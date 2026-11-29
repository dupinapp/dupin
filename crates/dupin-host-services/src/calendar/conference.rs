//! The link that joins an event's video call, read on the host from what its calendar holds, so
//! a guest gets the link without the notes around it.

use super::MAX_URL_BYTES;

/// The first link that joins a call of a provider Dupin knows, looked for in the event's
/// own URL, then its location, then its notes.
pub fn conference(url: Option<&str>, location: &str, notes: &str) -> Option<String> {
    url.into_iter()
        .chain([location, notes])
        .find_map(|text| candidates(text).find_map(joins))
}

/// Each `https://` in `text` and what follows it up to a character plain text never carries in
/// a link, without the punctuation a sentence puts after one.
fn candidates(text: &str) -> impl Iterator<Item = &str> {
    const SCHEME: &[u8] = b"https://";
    let bytes = text.as_bytes();
    // The search goes on after each candidate's end, so no stretch of text is scanned twice.
    let mut from = 0;
    std::iter::from_fn(move || {
        let at = from
            + bytes
                .get(from..)?
                .windows(SCHEME.len())
                .position(|window| window.eq_ignore_ascii_case(SCHEME))?;
        let rest = &text[at..];
        let end = rest
            .bytes()
            .position(|b| !b.is_ascii_graphic() || b"<>\"'`{}|\\^[]()".contains(&b))
            .unwrap_or(rest.len());
        from = at + end;
        let link = &rest[..end];
        let trimmed = link.trim_end_matches(['.', ',', ';', ':', '!', '?', '*']);
        // Dots right after a slash are a path segment, which the link must be judged with.
        let dots = if trimmed.ends_with('/') {
            link[trimmed.len()..].bytes().take_while(|&b| b == b'.').count()
        } else {
            0
        };
        Some(&link[..trimmed.len() + dots])
    })
}

/// `text` in its canonical spelling when it is an `https` link that joins a call. Anything two
/// parsers could read differently (user info, another port, backslashes, broken
/// percent-encoding, non-ASCII, a `.` or `..` segment a browser would resolve away) is refused
/// rather than rewritten.
pub(super) fn joins(text: &str) -> Option<String> {
    if text.len() > MAX_URL_BYTES || !text.bytes().all(|b| b.is_ascii_graphic() && b != b'\\') {
        return None;
    }
    let rest = text
        .get(..8)
        .filter(|scheme| scheme.eq_ignore_ascii_case("https://"))
        .map(|_| &text[8..])?;
    let (authority, tail) = rest.split_at(rest.find(['/', '?', '#']).unwrap_or(rest.len()));
    let host = match authority.split_once(':') {
        Some((host, "443")) => host,
        Some(_) => return None,
        None => authority,
    }
    .to_ascii_lowercase();
    if !is_domain(&host) || !percent_encoded(tail) {
        return None;
    }
    let path_end = tail.find(['?', '#']).unwrap_or(tail.len());
    let (path, after) = tail.split_at(path_end);
    let segments: Vec<&str> = path.split('/').skip(1).collect();
    if segments.iter().any(|segment| is_dot_segment(segment)) {
        return None;
    }
    let fragment = after.split_once('#').map(|(_, fragment)| fragment);
    let query = after
        .strip_prefix('?')
        .map(|query| query.split_once('#').map_or(query, |(query, _)| query));
    is_meeting(&host, &segments, query, fragment).then(|| format!("https://{host}{tail}"))
}

/// Whether the path joins a call on `host`, rather than reaching the provider's other pages.
fn is_meeting(host: &str, path: &[&str], query: Option<&str>, fragment: Option<&str>) -> bool {
    let nonempty = |segment: &&str| !segment.is_empty();
    if host == "meet.google.com" {
        return matches!(path, [code] if is_meet_code(code));
    }
    if within(host, "zoom.us") {
        return match path {
            ["j" | "w", id] => (9..=11).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit()),
            ["my", name] => nonempty(name),
            _ => false,
        };
    }
    match host {
        "teams.microsoft.com" => match path {
            ["l", "meetup-join", thread, ..] => nonempty(thread),
            ["meet", id] => !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()),
            _ => false,
        },
        "teams.live.com" => matches!(path, ["meet", id] if nonempty(id)),
        "facetime.apple.com" => matches!(path, ["join"]) && fragment.is_some_and(|f| !f.is_empty()),
        // A site's own subdomain: www.webex.com and webex.com are Cisco's pages.
        _ if within(host, "webex.com") && host != "www.webex.com" && host != "webex.com" => match path {
            ["meet" | "join", name] => nonempty(name),
            [site, "j.php"] => {
                nonempty(site)
                    && query.is_some_and(|query| {
                        query
                            .split('&')
                            .any(|pair| pair.strip_prefix("MTID=").is_some_and(|id| !id.is_empty()))
                    })
            }
            _ => false,
        },
        _ => false,
    }
}

/// `.` or `..`, written plainly or percent-encoded, which a browser resolves before it asks for
/// the page.
fn is_dot_segment(segment: &str) -> bool {
    let decoded = segment.to_ascii_lowercase().replace("%2e", ".");
    decoded == "." || decoded == ".."
}

/// A Meet code: three letters, four, then three, joined by hyphens.
fn is_meet_code(code: &str) -> bool {
    let parts: Vec<&str> = code.split('-').collect();
    matches!(parts.as_slice(), [a, b, c] if a.len() == 3 && b.len() == 4 && c.len() == 3)
        && parts
            .iter()
            .all(|part| part.bytes().all(|b| b.is_ascii_alphabetic()))
}

/// `host` is `domain` or one of its subdomains.
fn within(host: &str, domain: &str) -> bool {
    host.strip_suffix(domain)
        .is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
}

/// A lowercase DNS name of letters, digits and hyphens, with no empty label.
fn is_domain(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= 253
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}

/// Every `%` starts a byte written as two hex digits.
fn percent_encoded(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.iter().enumerate().all(|(at, &b)| {
        b != b'%'
            || bytes
                .get(at + 1..at + 3)
                .is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit))
    })
}

#[cfg(test)]
mod tests;
