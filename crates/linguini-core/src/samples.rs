//! Typed example inputs for schema hovers and generated message previews.

use crate::TypeKind;

/// A primitive example argument. Numeric spellings preserve decimal precision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveExample {
    /// A text argument, including an ISO date string.
    Text(&'static str),
    /// A numeric argument, including an epoch timestamp.
    Number(&'static str),
    /// A boolean argument.
    Boolean(bool),
}

impl TypeKind {
    /// Representative input followed by the additional cases used in CLI previews.
    pub const fn examples(self) -> &'static [PrimitiveExample] {
        use PrimitiveExample::{Boolean, Number, Text};
        match self {
            Self::String => &[Text("sample")],
            Self::Number => &[
                Number("0"),
                Number("1"),
                Number("2"),
                Number("5"),
                Number("-1"),
                Number("9007199254740991"),
            ],
            Self::Decimal => &[
                Number("0"),
                Number("1.25"),
                Number("-1.5"),
                Number("1234567890.123456789"),
            ],
            Self::Date => &[
                Text("2026-05-13"),
                Text("2026-05-13T12:00"),
                Text("2026-05-13T23:45:56.789+05:30"),
                Number("0"),
                Number("-1"),
            ],
            Self::Boolean => &[Boolean(false), Boolean(true)],
        }
    }
}
