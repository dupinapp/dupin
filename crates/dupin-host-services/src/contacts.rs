//! The `contacts` capability: reading the people in Contacts, never changing them.
//!
//! Reading needs macOS Contacts access. The service only reads its status, which never
//! prompts: while macOS hasn't been asked, a read fails with
//! [`ServiceError::NeedsPermission`], and only the app asks, from a deliberate action such as
//! Request Access or turning on a package that ships off.
//!
//! Each contact comes with the links that reach it: one that shows it in Contacts, and a
//! `mailto:`, `tel:` and `facetime:` URL for each address and number. The service builds them
//! from what it validated, so a row may open them and nothing else of the kind.

use dupin_broker::{OsAccess, OsPermission};
use serde::{Deserialize, Serialize};

use crate::service::{ServiceError, bounded, one_line};

pub const PERMISSION: OsPermission = OsPermission::Contacts;

pub const DEFAULT_CONTACTS: usize = 200;
/// The most contacts one read returns; a package pages through the rest by `offset`.
pub const MAX_CONTACTS: usize = 500;
/// What an extension's row `id` holds, so a contact's ID can be its row's.
pub const MAX_ID_BYTES: usize = 128;
/// What an extension's row title holds, so a name fits its row as it comes.
pub const MAX_NAME_BYTES: usize = 512;
pub const MAX_ORGANIZATION_BYTES: usize = 256;
pub const MAX_LABEL_BYTES: usize = 64;
/// The longest address SMTP delivers to.
pub const MAX_ADDRESS_BYTES: usize = 254;
pub const MAX_NUMBER_BYTES: usize = 64;
/// Of each contact's email addresses, and of its phone numbers.
pub const MAX_ENTRIES: usize = 16;
/// The most text one page holds, so a page of the longest contacts still fits the bridge's
/// reply and a catalogue part of rows made from it; the next page starts where it stopped.
pub const MAX_PAGE_TEXT_BYTES: usize = 256 * 1024;
/// The fewest digits a number dials with.
const MIN_DIGITS: usize = 3;
/// The most: E.164's 15, and room for a trunk or international prefix.
const MAX_DIGITS: usize = 20;

const LINK: &str = "addressbook://";

/// A contact as the backend reads it, before the service bounds it and builds its links.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Card {
    /// The identifier Contacts keeps for it.
    pub id: String,
    /// Its full name as Contacts writes it, empty for a company's card.
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub organization: Option<String>,
    #[serde(default)]
    pub emails: Vec<Entry>,
    #[serde(default)]
    pub phones: Vec<Entry>,
}

/// One labelled value of a card: an email address or a phone number.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// Such as “home” or “mobile”, as this Mac's language writes it.
    #[serde(default)]
    pub label: Option<String>,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Contact {
    /// Stable while the contact exists, up to [`MAX_ID_BYTES`].
    pub id: String,
    /// One line: the full name, or for a card without one its organisation, first address or
    /// first number.
    pub name: String,
    /// One line, left out when it is the name.
    pub organization: Option<String>,
    pub emails: Vec<Email>,
    pub phones: Vec<Phone>,
    /// Shows the contact in Contacts.
    pub link: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Email {
    pub label: Option<String>,
    pub address: String,
    /// `mailto:` and the address: a new message to it.
    pub url: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Phone {
    pub label: Option<String>,
    /// As the contact has it, such as “+44 20 7946 0000”.
    pub number: String,
    /// `tel:` and the digits it dials, without an extension.
    pub url: String,
    /// `facetime:` and the same digits.
    pub facetime: String,
}

/// One page of the contacts, and the `offset` of the next, if any follow.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Page {
    pub contacts: Vec<Contact>,
    pub next: Option<usize>,
}

/// Where contacts come from: Contacts.framework in `dupin-mac`, [`Fixture`] in tests.
pub trait Contacts: Send + Sync {
    /// macOS's answer for Contacts access, read without prompting.
    fn access(&self) -> OsAccess;
    /// Up to `limit` cards from the `offset`th, in the order Contacts lists them, and whether
    /// any follow.
    fn cards(&self, offset: usize, limit: usize) -> Result<(Vec<Card>, bool), ServiceError>;
    /// The card with `id`, or none when no contact has it.
    fn card(&self, id: &str) -> Result<Option<Card>, ServiceError>;
}

pub struct Service<C> {
    backend: C,
}

impl<C: Contacts> Service<C> {
    pub fn new(backend: C) -> Self {
        Self { backend }
    }

    /// Up to `limit` contacts from `offset`, [`DEFAULT_CONTACTS`] without one, and fewer once
    /// they hold [`MAX_PAGE_TEXT_BYTES`] of text. A card with no valid ID, or nothing to name it
    /// by, is left out, so a page may hold fewer.
    pub fn list(&self, offset: usize, limit: Option<usize>) -> Result<Page, ServiceError> {
        let limit = limit.unwrap_or(DEFAULT_CONTACTS);
        if !(1..=MAX_CONTACTS).contains(&limit) {
            return Err(ServiceError::Invalid(format!("the limit is 1–{MAX_CONTACTS}")));
        }
        self.allowed()?;
        let (cards, more) = self.backend.cards(offset, limit)?;
        let available = cards.len().min(limit);
        let (mut contacts, mut text, mut read) = (Vec::new(), 0, 0);
        for card in cards.into_iter().take(limit) {
            if let Some(contact) = Contact::of(card) {
                let bytes = contact.text_bytes();
                if !contacts.is_empty() && text + bytes > MAX_PAGE_TEXT_BYTES {
                    break;
                }
                text += bytes;
                contacts.push(contact);
            }
            read += 1;
        }
        Ok(Page {
            contacts,
            next: (more || read < available).then(|| offset.saturating_add(read)),
        })
    }

    /// The contact with `id`, or none when no contact has it.
    pub fn get(&self, id: &str) -> Result<Option<Contact>, ServiceError> {
        if !is_id(id) {
            return Err(ServiceError::Invalid(format!(
                "a contact's `id` is 1 to {MAX_ID_BYTES} letters, digits, `-`, `_`, `.` or `:`"
            )));
        }
        self.allowed()?;
        Ok(self
            .backend
            .card(id)?
            .filter(|card| card.id == id)
            .and_then(Contact::of))
    }

    fn allowed(&self) -> Result<(), ServiceError> {
        match ServiceError::from_access(PERMISSION, self.backend.access()) {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

impl Contact {
    fn of(card: Card) -> Option<Self> {
        if !is_id(&card.id) {
            return None;
        }
        let emails: Vec<_> = card
            .emails
            .into_iter()
            .filter_map(Email::of)
            .take(MAX_ENTRIES)
            .collect();
        let phones: Vec<_> = card
            .phones
            .into_iter()
            .filter_map(Phone::of)
            .take(MAX_ENTRIES)
            .collect();
        let organization = text(
            card.organization.as_deref().unwrap_or_default(),
            MAX_ORGANIZATION_BYTES,
        );
        let name = text(&card.name, MAX_NAME_BYTES)
            .or_else(|| organization.clone())
            .or_else(|| emails.first().map(|email| email.address.clone()))
            .or_else(|| phones.first().map(|phone| phone.number.clone()))?;
        Some(Self {
            link: format!("{LINK}{}", card.id),
            organization: organization.filter(|organization| *organization != name),
            id: card.id,
            name,
            emails,
            phones,
        })
    }
}

impl Contact {
    /// The text the contact carries, as its JSON spells it out.
    fn text_bytes(&self) -> usize {
        let label = |label: &Option<String>| label.as_ref().map_or(0, String::len);
        self.id.len()
            + self.name.len()
            + self.organization.as_ref().map_or(0, String::len)
            + self.link.len()
            + self
                .emails
                .iter()
                .map(|email| label(&email.label) + email.address.len() + email.url.len())
                .sum::<usize>()
            + self
                .phones
                .iter()
                .map(|phone| {
                    label(&phone.label) + phone.number.len() + phone.url.len() + phone.facetime.len()
                })
                .sum::<usize>()
    }
}

impl Email {
    fn of(entry: Entry) -> Option<Self> {
        let address = entry.value.trim();
        if !is_address(address) {
            return None;
        }
        Some(Self {
            label: label(entry.label),
            url: format!("mailto:{}", encoded(address)),
            address: address.to_owned(),
        })
    }
}

impl Phone {
    fn of(entry: Entry) -> Option<Self> {
        let number = text(&entry.value, MAX_NUMBER_BYTES)?;
        let digits = dialled(&number)?;
        Some(Self {
            label: label(entry.label),
            url: format!("tel:{digits}"),
            facetime: format!("facetime:{digits}"),
            number,
        })
    }
}

/// `text` as one line of at most `max` bytes, or none when nothing is left.
fn text(text: &str, max: usize) -> Option<String> {
    let line = bounded(one_line(text), max);
    (!line.is_empty()).then_some(line)
}

fn label(label: Option<String>) -> Option<String> {
    text(label.as_deref().unwrap_or_default(), MAX_LABEL_BYTES)
}

/// An identifier as Contacts writes them, such as `410FE041-5C4E-48DA-B4DE-04C15EA3DBAC:ABPerson`,
/// which goes into a link as it is.
pub fn is_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_ID_BYTES
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:".contains(&byte))
}

/// One `@` between a non-empty local part and a domain with a dot, at most
/// [`MAX_ADDRESS_BYTES`], with no space, control character or anything that separates or
/// quotes addresses, which a mail client could read as more than one recipient.
fn is_address(address: &str) -> bool {
    let Some((local, domain)) = address.rsplit_once('@') else {
        return false;
    };
    address.len() <= MAX_ADDRESS_BYTES
        && !local.is_empty()
        && !local.contains('@')
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !address
            .chars()
            .any(|ch| ch.is_whitespace() || ch.is_control() || ",;:<>()[]\\\"".contains(ch))
}

/// `address` with every byte outside the few a `mailto:` address keeps as written
/// percent-encoded, so nothing in it can add a subject, a body or another recipient.
fn encoded(address: &str) -> String {
    let mut url = String::with_capacity(address.len());
    for byte in address.bytes() {
        if byte.is_ascii_alphanumeric() || b"@.-_+".contains(&byte) {
            url.push(char::from(byte));
        } else {
            url.push_str(&format!("%{byte:02X}"));
        }
    }
    url
}

/// The digits `number` dials, with a leading `+`: the whole number, its letters as a phone's
/// keypad spells them (`1-800-FLOWERS`), without an extension or pause written after it
/// (`x12`, `ext. 12`, `,12`, `;ext=12`), which a link can't dial. None when it holds anything
/// else a phone number doesn't, or fewer than [`MIN_DIGITS`] or more than [`MAX_DIGITS`] digits.
fn dialled(number: &str) -> Option<String> {
    let mut dial = String::new();
    for ch in without_extension(number).chars() {
        match ch {
            '0'..='9' => dial.push(ch),
            '+' if dial.is_empty() => dial.push(ch),
            ' ' | '\u{a0}' | '-' | '.' | '(' | ')' | '/' => {}
            letter if letter.is_ascii_alphabetic() => dial.push(keypad(letter)),
            _ => return None,
        }
    }
    let digits = dial.bytes().filter(u8::is_ascii_digit).count();
    (MIN_DIGITS..=MAX_DIGITS).contains(&digits).then_some(dial)
}

/// `number` without an extension or pause after it: digits at its end that follow `x`, `ext`,
/// `ext.`, `ext=` or a run of `,` and `;`, after a number of its own.
fn without_extension(number: &str) -> &str {
    let trimmed = number.trim_end();
    let digits = trimmed.trim_end_matches(|ch: char| ch.is_ascii_digit());
    if digits.len() == trimmed.len() {
        return number;
    }
    let before = digits.trim_end();
    let lower = before.to_ascii_lowercase();
    let marker = ["ext=", "ext.", "ext", "x"]
        .into_iter()
        .find(|marker| lower.ends_with(marker))
        .map(str::len)
        .or_else(|| {
            let pauses = before.len() - before.trim_end_matches([',', ';']).len();
            (pauses > 0).then_some(pauses)
        });
    let Some(marker) = marker else {
        return number;
    };
    let main = before[..before.len() - marker].trim_end_matches([';', ' ', '\u{a0}']);
    if main.bytes().filter(u8::is_ascii_digit).count() < MIN_DIGITS {
        return number;
    }
    main
}

/// The digit a phone's keypad puts `letter` on.
fn keypad(letter: char) -> char {
    match letter.to_ascii_uppercase() {
        'A'..='C' => '2',
        'D'..='F' => '3',
        'G'..='I' => '4',
        'J'..='L' => '5',
        'M'..='O' => '6',
        'P'..='S' => '7',
        'T'..='V' => '8',
        _ => '9',
    }
}

/// Fixed cards, in the order Contacts would list them.
#[derive(Clone, Debug)]
pub struct Fixture {
    pub access: OsAccess,
    pub cards: Vec<Card>,
}

impl Contacts for Fixture {
    fn access(&self) -> OsAccess {
        self.access
    }

    fn cards(&self, offset: usize, limit: usize) -> Result<(Vec<Card>, bool), ServiceError> {
        let cards: Vec<_> = self.cards.iter().skip(offset).take(limit).cloned().collect();
        Ok((cards, offset.saturating_add(limit) < self.cards.len()))
    }

    fn card(&self, id: &str) -> Result<Option<Card>, ServiceError> {
        Ok(self.cards.iter().find(|card| card.id == id).cloned())
    }
}

#[cfg(test)]
mod tests;
