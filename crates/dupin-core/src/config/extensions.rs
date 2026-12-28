use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, de::Error};

pub(super) const DEFAULT_ENABLED: bool = false;
pub const MAX_PREFERENCES: usize = 16;
pub const MAX_TEXT_BYTES: usize = 1024;

pub fn valid_text(text: &str) -> bool {
    text.len() <= MAX_TEXT_BYTES
        && !text
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
}

pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

pub(super) fn preferences<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, BTreeMap<String, String>>, D::Error> {
    let packages = BTreeMap::<String, BTreeMap<String, String>>::deserialize(deserializer)?;
    for (package, fields) in &packages {
        super::check_command_name(package).map_err(D::Error::custom)?;
        if fields.len() > MAX_PREFERENCES
            || fields
                .iter()
                .any(|(name, value)| !valid_name(name) || !valid_text(value))
        {
            return Err(D::Error::custom(format!(
                "Invalid extension_preferences for {package}. Use up to {MAX_PREFERENCES} named single-line strings of at most {MAX_TEXT_BYTES} bytes each."
            )));
        }
    }
    Ok(packages)
}
