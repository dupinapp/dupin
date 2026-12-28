use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Calendar {
    #[schemars(
        description = "Turns Calendar search on and reserves the cal keyword. Settings → Search → Calendar search."
    )]
    pub enabled: bool,
}
