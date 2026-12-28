use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::item::{SYMBOL_PREFIX, is_symbol_name};

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[schemars(
    description = "\"off\", \"flow\", a package's shader as \"ext:<package>/<shader>\", or the path to a WGSL file."
)]
#[serde(from = "String", into = "String")]
pub enum Backdrop {
    Flow,
    #[default]
    Off,
    File(String),
    Package {
        package: String,
        shader: String,
    },
}

const PACKAGE_PREFIX: &str = "ext:";

impl From<String> for Backdrop {
    fn from(value: String) -> Self {
        match value.as_str() {
            "flow" => Backdrop::Flow,
            "off" => Backdrop::Off,
            _ => match value
                .strip_prefix(PACKAGE_PREFIX)
                .and_then(|pick| pick.split_once('/'))
                .filter(|(package, shader)| !package.is_empty() && !shader.is_empty())
            {
                Some((package, shader)) => Backdrop::Package {
                    package: package.to_owned(),
                    shader: shader.to_owned(),
                },
                None => Backdrop::File(value),
            },
        }
    }
}

impl From<Backdrop> for String {
    fn from(value: Backdrop) -> Self {
        match value {
            Backdrop::Flow => "flow".into(),
            Backdrop::Off => "off".into(),
            Backdrop::File(path) => path,
            Backdrop::Package { package, shader } => format!("{PACKAGE_PREFIX}{package}/{shader}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields, try_from = "ThemeValues")]
pub struct Theme {
    pub panel_width: u16,
    pub row_height: u16,
    pub corner_radius: u16,
    pub background_opacity: u8,
    pub font_size: u16,
    pub font_family: FontFamily,
    pub search_icon: SearchIcon,
    pub light: Colors,
    pub dark: Colors,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[schemars(
    description = "\"system\" (San Francisco), \"monospace\" (SF Mono), or an installed family's name."
)]
#[serde(from = "String", into = "String")]
pub enum FontFamily {
    #[default]
    System,
    Monospace,
    Named(String),
}

impl From<String> for FontFamily {
    fn from(value: String) -> Self {
        match value.as_str() {
            "system" => FontFamily::System,
            "monospace" => FontFamily::Monospace,
            _ => FontFamily::Named(value),
        }
    }
}

impl From<FontFamily> for String {
    fn from(value: FontFamily) -> Self {
        match value {
            FontFamily::System => "system".into(),
            FontFamily::Monospace => "monospace".into(),
            FontFamily::Named(name) => name,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[schemars(description = "\"sf:\" and an SF Symbol's name, or up to 8 characters of text.")]
#[serde(from = "String", into = "String")]
pub enum SearchIcon {
    Symbol(String),
    Text(String),
}

pub const DEFAULT_SEARCH_SYMBOL: &str = "magnifyingglass";

const MAX_SEARCH_ICON_TEXT: usize = 8;

impl Default for SearchIcon {
    fn default() -> Self {
        SearchIcon::Symbol(DEFAULT_SEARCH_SYMBOL.into())
    }
}

impl From<String> for SearchIcon {
    fn from(value: String) -> Self {
        match value.strip_prefix(SYMBOL_PREFIX) {
            Some(name) => SearchIcon::Symbol(name.into()),
            None => SearchIcon::Text(value),
        }
    }
}

impl From<SearchIcon> for String {
    fn from(value: SearchIcon) -> Self {
        match value {
            SearchIcon::Symbol(name) => format!("{SYMBOL_PREFIX}{name}"),
            SearchIcon::Text(text) => text,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Colors {
    #[schemars(description = "The panel's background tint, as #RRGGBB.")]
    pub background: Option<String>,
    #[schemars(description = "The primary text colour, as #RRGGBB.")]
    pub text: Option<String>,
    #[schemars(description = "The secondary text colour, as #RRGGBB.")]
    pub secondary: Option<String>,
    #[schemars(description = "The accent colour, as #RRGGBB.")]
    pub accent: Option<String>,
    #[schemars(description = "The text colour on the selected row, as #RRGGBB.")]
    pub selected_text: Option<String>,
    #[schemars(description = "The hover colour, as #RRGGBB.")]
    pub hover: Option<String>,
    #[schemars(description = "The colour of separator lines, as #RRGGBB.")]
    pub separator: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
struct ThemeValues {
    #[schemars(description = "The panel's width, from 400 to 1200 points.")]
    panel_width: u16,
    #[schemars(
        description = "Each result row's height, from 52 to 100 points and at least 3 × font_size + 7."
    )]
    row_height: u16,
    #[schemars(description = "The panel's corner radius, from 0 to 32 points; applies after a relaunch.")]
    corner_radius: u16,
    #[schemars(
        description = "How opaque the theme background is over Liquid Glass, from 0 to 100 per cent."
    )]
    background_opacity: u8,
    #[schemars(description = "The font size, from 12 to 20 points.")]
    font_size: u16,
    #[schemars(
        description = "The font: \"system\" (San Francisco), \"monospace\" (SF Mono), or an installed family's name; a comma-separated list tries each in order."
    )]
    font_family: FontFamily,
    #[schemars(
        description = "What stands before the query field: \"sf:\" and an SF Symbol's name, or up to 8 characters of text."
    )]
    search_icon: SearchIcon,
    #[schemars(description = "Colours used in light appearance; an omitted colour uses the system palette.")]
    light: Colors,
    #[schemars(description = "Colours used in dark appearance; an omitted colour uses the system palette.")]
    dark: Colors,
}
impl Default for Theme {
    fn default() -> Self {
        Self {
            panel_width: 680,
            row_height: 52,
            corner_radius: 14,
            background_opacity: 45,
            font_size: 15,
            font_family: FontFamily::System,
            search_icon: SearchIcon::default(),
            light: Colors::default(),
            dark: Colors::default(),
        }
    }
}
impl Default for ThemeValues {
    fn default() -> Self {
        let t = Theme::default();
        Self {
            panel_width: t.panel_width,
            row_height: t.row_height,
            corner_radius: t.corner_radius,
            background_opacity: t.background_opacity,
            font_size: t.font_size,
            font_family: t.font_family,
            search_icon: t.search_icon,
            light: t.light,
            dark: t.dark,
        }
    }
}
impl TryFrom<ThemeValues> for Theme {
    type Error = String;
    fn try_from(v: ThemeValues) -> Result<Self, String> {
        if !(400..=1200).contains(&v.panel_width)
            || !(52..=100).contains(&v.row_height)
            || v.corner_radius > 32
            || v.background_opacity > 100
            || !(12..=20).contains(&v.font_size)
            || v.row_height < v.font_size * 3 + 7
        {
            return Err("theme values out of range: width 400..1200, rows 52..100 and at least 3 * font_size + 7, radius 0..32, background_opacity 0..100, font 12..20".into());
        }
        if let FontFamily::Named(name) = &v.font_family
            && name.trim().is_empty()
        {
            return Err("theme font_family must not be empty".into());
        }
        let search_icon_fits = match &v.search_icon {
            SearchIcon::Symbol(name) => is_symbol_name(name),
            SearchIcon::Text(text) => {
                !text.trim().is_empty()
                    && text.chars().count() <= MAX_SEARCH_ICON_TEXT
                    && !text.chars().any(char::is_control)
            }
        };
        if !search_icon_fits {
            return Err(format!(
                "theme search_icon must be \"{SYMBOL_PREFIX}\" and an SF Symbol's name, or 1..{MAX_SEARCH_ICON_TEXT} characters of text"
            ));
        }
        for c in [&v.light, &v.dark] {
            for value in [
                &c.background,
                &c.text,
                &c.secondary,
                &c.accent,
                &c.selected_text,
                &c.hover,
                &c.separator,
            ]
            .into_iter()
            .flatten()
            {
                if value.len() != 7
                    || !value.starts_with('#')
                    || !value[1..].bytes().all(|b| b.is_ascii_hexdigit())
                {
                    return Err("theme colors must be #RRGGBB".into());
                }
            }
        }
        Ok(Self {
            panel_width: v.panel_width,
            row_height: v.row_height,
            corner_radius: v.corner_radius,
            background_opacity: v.background_opacity,
            font_size: v.font_size,
            font_family: v.font_family,
            search_icon: v.search_icon,
            light: v.light,
            dark: v.dark,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Backdrop, Theme};
    use crate::config::Config;

    #[test]
    fn reads_the_backdrop() {
        assert_eq!(Config::default().backdrop, Backdrop::Off);
        let read = |v: &str| {
            Config::parse(&format!(r#"{{ "backdrop": "{v}" }}"#))
                .unwrap()
                .backdrop
        };
        assert_eq!(read("off"), Backdrop::Off);
        assert_eq!(read("flow"), Backdrop::Flow);
        assert_eq!(
            read("~/shaders/waves.wgsl"),
            Backdrop::File("~/shaders/waves.wgsl".into())
        );
        let grid = Backdrop::Package {
            package: "neon".into(),
            shader: "grid".into(),
        };
        assert_eq!(read("ext:neon/grid"), grid);
        assert_eq!(String::from(grid), "ext:neon/grid");
        for file in ["ext:neon", "ext:neon/", "ext:/grid"] {
            assert_eq!(read(file), Backdrop::File(file.into()));
        }
    }

    #[test]
    fn themes_round_trip_and_reject_invalid_geometry_and_colors() {
        let config = Config::parse(
            r##"{
  "theme": {
    "panel_width": 400,
    "row_height": 100,
    "font_size": 20,
    "font_family": "monospace",
    "dark": { "accent": "#123456" }
  }
}"##,
        )
        .unwrap();
        assert_eq!(
            Config::parse(&serde_json::to_string(&config).unwrap()).unwrap(),
            config
        );
        for field in [
            r#""panel_width": 399"#,
            r#""panel_width": 1201"#,
            r#""row_height": 51"#,
            r#""row_height": 101"#,
            r#""font_size": 11"#,
            r#""font_size": 21"#,
            r#""corner_radius": 33"#,
            r#""font_size": 20"#,
            r#""panel_width": NaN"#,
            r#""row_height": Infinity"#,
            r#""corner_radius": -1"#,
            r#""font_family": """#,
            r#""font_family": "   ""#,
            r##""light": { "accent": "#GG0000" }"##,
            r#""dark": { "text": "red" }"#,
        ] {
            assert!(
                Config::parse(&format!(r#"{{ "theme": {{ {field} }} }}"#)).is_err(),
                "{field}"
            );
        }
        assert_eq!(Config::parse("").unwrap().theme, Theme::default());
    }

    #[test]
    fn search_icon_is_a_symbol_or_short_text() {
        use super::SearchIcon;
        let read = |v: &str| Config::parse(&format!(r#"{{ "theme": {{ "search_icon": "{v}" }} }}"#));
        assert_eq!(
            Theme::default().search_icon,
            SearchIcon::Symbol("magnifyingglass".into())
        );
        assert_eq!(
            read("sf:sparkle").unwrap().theme.search_icon,
            SearchIcon::Symbol("sparkle".into())
        );
        assert_eq!(read("λ").unwrap().theme.search_icon, SearchIcon::Text("λ".into()));
        assert_eq!(
            read("🔎").unwrap().theme.search_icon,
            SearchIcon::Text("🔎".into())
        );
        for value in ["", "   ", "sf:", "sf:moon fill", "sf:../moon", "far too long"] {
            assert!(read(value).is_err(), "{value}");
        }
        let config = read("sf:moon.fill").unwrap();
        assert_eq!(
            Config::parse(&serde_json::to_string(&config).unwrap()).unwrap(),
            config
        );
    }

    #[test]
    fn font_family_names_installed_fonts() {
        use super::FontFamily;
        let family = |v: &str| {
            Config::parse(&format!(r#"{{ "theme": {{ "font_family": "{v}" }} }}"#))
                .unwrap()
                .theme
                .font_family
        };
        assert_eq!(family("system"), FontFamily::System);
        assert_eq!(family("monospace"), FontFamily::Monospace);
        assert_eq!(
            family("JetBrains Mono"),
            FontFamily::Named("JetBrains Mono".into())
        );
        assert_eq!(
            family("Iosevka, JetBrains Mono"),
            FontFamily::Named("Iosevka, JetBrains Mono".into())
        );
        let config = Config::parse(r#"{ "theme": { "font_family": "JetBrains Mono" } }"#).unwrap();
        assert_eq!(
            Config::parse(&serde_json::to_string(&config).unwrap()).unwrap(),
            config
        );
    }
}
