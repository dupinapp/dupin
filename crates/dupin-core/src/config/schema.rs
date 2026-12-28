use schemars::generate::SchemaSettings;
use serde_json::{Value, json};

use super::Config;
use super::source::{SCHEMA_KEY, SCHEMA_URL};

pub fn schema() -> String {
    let generator = SchemaSettings::draft07().into_generator();
    let mut schema = generator.into_root_schema_for::<Config>().to_value();
    if let Value::Object(root) = &mut schema {
        root.insert("$id".into(), SCHEMA_URL.into());
        root.insert("title".into(), "Dupin configuration".into());
        if let Some(Value::Object(properties)) = root.get_mut("properties") {
            properties.insert(
                SCHEMA_KEY.into(),
                json!({ "type": "string", "description": "The JSON Schema this file follows." }),
            );
        }
    }
    let mut text = serde_json::to_string_pretty(&schema).expect("a schema serializes");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_published_schema_is_up_to_date() {
        assert!(
            include_str!("../../../../website/public/config.schema.json") == super::schema(),
            "website/public/config.schema.json is out of date; run `just config-schema`"
        );
    }
}
