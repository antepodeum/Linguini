use std::fmt;
use std::str::FromStr;

/// An unknown spelling or malformed value at the source-formatting boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidFormatValue {
    domain: &'static str,
    value: String,
}

impl InvalidFormatValue {
    fn new(domain: &'static str, value: &str) -> Self {
        Self {
            domain,
            value: value.to_owned(),
        }
    }
}

impl fmt::Display for InvalidFormatValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "invalid {} value {:?}", self.domain, self.value)
    }
}

impl std::error::Error for InvalidFormatValue {}

// One definition owns variants, source spellings/aliases, parsing, and completion values.
macro_rules! closed_values {
    ($(#[$meta:meta])* pub enum $name:ident {
        $($(#[$variant_meta:meta])* $variant:ident => [$spelling:literal $(, $alias:literal)*]),* $(,)?
    }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name {
            $($(#[$variant_meta])* $variant),*
        }

        impl $name {
            /// Every semantic variant in stable source order.
            pub const fn all() -> &'static [Self] { &[$(Self::$variant),*] }

            /// Accepted source spellings, including aliases, in stable source order.
            pub const fn spellings() -> &'static [&'static str] {
                &[$($spelling $(, $alias)*),*]
            }

            /// Parse an exact source spelling at the input boundary.
            pub fn parse(value: &str) -> Option<Self> {
                match value {
                    $($spelling $(| $alias)* => Some(Self::$variant),)*
                    _ => None,
                }
            }

            /// Canonical source spelling for serialization and diagnostics.
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $spelling),* }
            }
        }

        impl FromStr for $name {
            type Err = InvalidFormatValue;
            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Self::parse(value).ok_or_else(|| InvalidFormatValue::new(stringify!($name), value))
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(self.as_str())
            }
        }
    };
}

closed_values! {
    /// Supported number notation and scaling.
    pub enum NumberStyle {
        /// Locale decimal notation.
        #[default]
        Decimal => ["decimal"],
        /// Percent notation, scaling the input by one hundred.
        Percent => ["percent"],
        /// Per-mille notation, scaling the input by one thousand.
        PerMille => ["permille"],
        /// Locale scientific notation.
        Scientific => ["scientific"],
        /// Scientific notation with exponents grouped in threes.
        Engineering => ["engineering"],
        /// Locale's abbreviated compact notation.
        CompactShort => ["compactShort"],
        /// Locale's written compact notation.
        CompactLong => ["compactLong"],
    }
}

closed_values! {
    /// Currency marker selected before pattern compilation.
    pub enum CurrencyDisplay {
        /// Standard locale currency symbol.
        #[default]
        Symbol => ["symbol"],
        /// The three-letter currency code.
        Code => ["code"],
        /// Narrow locale symbol with standard-symbol fallback.
        NarrowSymbol => ["narrowSymbol"],
        /// Localized currency display name with cardinal inflection.
        Name => ["name"],
    }
}

closed_values! {
    /// Currency notation and scaling.
    pub enum CurrencyStyle {
        /// Full amount using the currency's own precision.
        #[default]
        Standard => ["standard"],
        /// Locale-specific currency abbreviations and compact rounding.
        CompactShort => ["compactShort"],
    }
}

closed_values! {
    /// Currency precision and rounding policy.
    pub enum CurrencyUsage {
        /// Standard currency precision.
        #[default]
        Standard => ["standard"],
        /// Pinned cash precision and rounding increment.
        Cash => ["cash"],
    }
}

closed_values! {
    /// CLDR date or clock presentation width.
    pub enum DateStyle {
        /// Full presentation width.
        Full => ["full"],
        /// Long presentation width.
        Long => ["long"],
        /// Medium presentation width; the default for date-only output.
        #[default]
        Medium => ["medium"],
        /// Short presentation width.
        Short => ["short"],
    }
}

closed_values! {
    /// Supported calendar selection, independent of target syntax.
    pub enum DateCalendar {
        /// Gregorian display and territory week conventions.
        #[default]
        Gregorian => ["gregory", "gregorian"],
        /// Gregorian display with ISO week-convention defaults.
        Iso8601 => ["iso8601"],
        /// Buddhist calendar year and era.
        Buddhist => ["buddhist"],
        /// Republic of China calendar years and eras.
        Roc => ["roc"],
        /// Japanese era-based calendar years.
        Japanese => ["japanese"],
        /// Indian national calendar (Saka era).
        Indian => ["indian"],
    }
}

/// A syntactically valid, canonical uppercase three-letter currency code.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CurrencyCode([u8; 3]);

impl CurrencyCode {
    /// Validate and canonicalize an open currency code at the input boundary.
    pub fn parse(value: &str) -> Option<Self> {
        let bytes = value.as_bytes();
        if bytes.len() != 3 || !bytes.iter().all(u8::is_ascii_alphabetic) {
            return None;
        }
        Some(Self([
            bytes[0].to_ascii_uppercase(),
            bytes[1].to_ascii_uppercase(),
            bytes[2].to_ascii_uppercase(),
        ]))
    }

    /// Canonical uppercase spelling for CLDR lookup and source serialization.
    pub fn as_str(&self) -> &str {
        std::str::from_utf8(&self.0).expect("currency codes contain only ASCII letters")
    }
}

impl FromStr for CurrencyCode {
    type Err = InvalidFormatValue;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value).ok_or_else(|| InvalidFormatValue::new("CurrencyCode", value))
    }
}

impl fmt::Debug for CurrencyCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("CurrencyCode")
            .field(&self.as_str())
            .finish()
    }
}

impl fmt::Display for CurrencyCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// A nonempty ASCII date skeleton, resolved against locale data during planning.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateSkeleton(String);

impl DateSkeleton {
    /// Common clock skeletons whose hour cycle is selected from the locale's preferences.
    pub const LOCALE_CLOCKS: &'static [&'static str] = &["j", "jm", "J", "Jm", "C", "Cm"];

    /// Week years use the calendar's year layout, including any era or suffix.
    pub const WEEK_YEARS: &'static [&'static str] = &["Y", "YY", "YYYY"];

    /// Local weekday widths resolved against the calendar's weekday pattern.
    pub const WEEKDAYS: &'static [&'static str] = &[
        "E", "EE", "EEE", "EEEE", "EEEEE", "EEEEEE", "e", "ee", "eee", "eeee", "eeeee", "eeeeee",
        "c", "cc", "ccc", "cccc", "ccccc", "cccccc",
    ];

    /// Single-field skeletons that can be compiled without a locale-specific layout.
    /// Their output still uses the selected calendar, locale symbols, and time zone.
    pub const STANDALONE: &'static [&'static str] = &[
        "A",
        "AAAAAAAA",
        "B",
        "BB",
        "BBB",
        "BBBB",
        "BBBBB",
        "D",
        "DD",
        "DDD",
        "F",
        "G",
        "GG",
        "GGG",
        "GGGG",
        "GGGGG",
        "O",
        "OOOO",
        "Q",
        "QQ",
        "QQQ",
        "QQQQ",
        "QQQQQ",
        "S",
        "SS",
        "SSS",
        "V",
        "VV",
        "VVV",
        "VVVV",
        "X",
        "XX",
        "XXX",
        "XXXX",
        "XXXXX",
        "Z",
        "ZZ",
        "ZZZ",
        "ZZZZ",
        "ZZZZZ",
        "a",
        "aa",
        "aaa",
        "aaaa",
        "aaaaa",
        "b",
        "bb",
        "bbb",
        "bbbb",
        "bbbbb",
        "g",
        "ggggggggg",
        "m",
        "q",
        "qq",
        "qqq",
        "qqqq",
        "qqqqq",
        "r",
        "rrrr",
        "s",
        "u",
        "uuuu",
        "v",
        "vvvv",
        "x",
        "xx",
        "xxx",
        "xxxx",
        "xxxxx",
        "z",
        "zz",
        "zzz",
        "zzzz",
    ];

    /// Whether a standalone request is available without a localized layout.
    pub fn is_standalone(value: &str) -> bool {
        Self::STANDALONE.contains(&value)
            || value.as_bytes().first().is_some_and(|&symbol| {
                matches!(symbol, b'A' | b'S' | b'g' | b'r' | b'u')
                    && value.bytes().all(|other| other == symbol)
            })
    }

    /// Validate source syntax; availability and field widths are checked during date planning.
    pub fn parse(value: &str) -> Option<Self> {
        (!value.is_empty() && value.bytes().all(|byte| byte.is_ascii_alphabetic()))
            .then(|| Self(value.to_owned()))
    }

    /// Source spelling used for locale pattern selection.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for DateSkeleton {
    type Err = InvalidFormatValue;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::parse(value).ok_or_else(|| InvalidFormatValue::new("DateSkeleton", value))
    }
}

impl fmt::Display for DateSkeleton {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}
