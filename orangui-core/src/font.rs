//! The typeface an app sets its words in: JetBrains Mono, the default, or Iosevka Aile, picked
//! in the app's Settings and kept on the device like the theme. The sites stay JetBrains Mono.

use serde::{Deserialize, Serialize};

/// The typeface an app's words are set in. Logos and anything set in columns keep JetBrains Mono
/// under either face. Serializes by variant name (`"JetBrainsMono"`, `"IosevkaAile"`), the form
/// Cairn stores.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Font {
    /// Monospaced, the default.
    #[default]
    JetBrainsMono,
    /// Proportional, so more words fit on a line.
    IosevkaAile,
}

impl Font {
    /// Every option, in the order Settings shows them.
    pub const ALL: [Self; 2] = [Self::JetBrainsMono, Self::IosevkaAile];

    /// The typeface's name, which its option shows.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::JetBrainsMono => "JetBrains Mono",
            Self::IosevkaAile => "Iosevka Aile",
        }
    }

    /// The CSS font family that draws this face, for an option drawn in its own face.
    #[must_use]
    pub const fn family(self) -> &'static str {
        match self {
            Self::JetBrainsMono => "\"JetBrains Mono\", monospace",
            Self::IosevkaAile => "\"Iosevka Aile\", \"JetBrains Mono\", sans-serif",
        }
    }

    /// The class the host puts on its themed element to set its words in this face. The
    /// default needs none.
    #[must_use]
    pub const fn class(self) -> &'static str {
        match self {
            Self::JetBrainsMono => "",
            Self::IosevkaAile => "font-aile",
        }
    }

    /// The face a stored value names: its JSON as [`Font`] serializes, or the default when it
    /// names none, so a stored pick never leaves the app without a face.
    #[must_use]
    pub fn from_stored(json: &str) -> Self {
        parse_stored(json).unwrap_or_default()
    }
}

/// `"JetBrainsMono"` or `"IosevkaAile"`, quoted as JSON writes a unit variant, as a [`Font`].
fn parse_stored(json: &str) -> Option<Font> {
    match json.trim() {
        "\"JetBrainsMono\"" => Some(Font::JetBrainsMono),
        "\"IosevkaAile\"" => Some(Font::IosevkaAile),
        _ => None,
    }
}

/// The stored JSON for `font`, as [`Font::from_stored`] reads it back.
#[must_use]
pub const fn stored(font: Font) -> &'static str {
    match font {
        Font::JetBrainsMono => "\"JetBrainsMono\"",
        Font::IosevkaAile => "\"IosevkaAile\"",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jetbrains_mono_is_the_default_and_needs_no_class() {
        assert_eq!(Font::default(), Font::JetBrainsMono);
        assert_eq!(Font::JetBrainsMono.class(), "");
        assert_eq!(Font::IosevkaAile.class(), "font-aile");
    }

    #[test]
    fn a_stored_pick_round_trips_and_anything_else_is_the_default() {
        for font in Font::ALL {
            assert_eq!(Font::from_stored(stored(font)), font);
        }
        for junk in ["", "null", "\"Comic Sans\"", "IosevkaAile", "{}"] {
            assert_eq!(Font::from_stored(junk), Font::JetBrainsMono, "{junk:?}");
        }
    }

    #[test]
    fn the_stored_form_is_what_serde_writes_and_reads() {
        for font in Font::ALL {
            let json = serde_json::to_string(&font).unwrap();
            assert_eq!(stored(font), json, "{font:?}");
            assert_eq!(serde_json::from_str::<Font>(stored(font)).unwrap(), font);
        }
    }

    #[test]
    fn settings_shows_the_default_first() {
        assert_eq!(Font::ALL.first(), Some(&Font::JetBrainsMono));
        assert_eq!(Font::IosevkaAile.label(), "Iosevka Aile");
        assert!(Font::IosevkaAile.family().starts_with("\"Iosevka Aile\""));
    }
}
