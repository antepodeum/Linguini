//! The pinned layouts and display names used for long currency formatting.

/// Cardinal categories used by currency layouts and display names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum CurrencyUnitCount {
    Zero,
    One,
    Two,
    Few,
    Many,
    Other,
}

impl CurrencyUnitCount {
    pub(super) const LEN: usize = Self::Other as usize + 1;

    /// Interpret a count spelling at the CLDR data boundary.
    pub fn parse(count: &str) -> Option<Self> {
        Some(match count {
            "zero" => Self::Zero,
            "one" => Self::One,
            "two" => Self::Two,
            "few" => Self::Few,
            "many" => Self::Many,
            "other" => Self::Other,
            _ => return None,
        })
    }

    /// The pinned CLDR spelling for this category.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Zero => "zero",
            Self::One => "one",
            Self::Two => "two",
            Self::Few => "few",
            Self::Many => "many",
            Self::Other => "other",
        }
    }
}

/// A currency display-name layout whose two placeholders have already been resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct CurrencyUnitLayout {
    /// True if the name precedes the amount.
    pub name_first: bool,
    /// Literal text between the name and amount.
    pub separator: &'static str,
}

/// Currency name/layout choices after locale and category fallback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrencyUnitForms {
    pub(super) layouts: [CurrencyUnitLayout; CurrencyUnitCount::LEN],
    pub(super) names: [Option<&'static str>; CurrencyUnitCount::LEN],
}

impl CurrencyUnitForms {
    /// Resolve a cardinal form. An absent name uses the original currency code.
    pub const fn get(
        &self,
        count: CurrencyUnitCount,
    ) -> (CurrencyUnitLayout, Option<&'static str>) {
        (self.layouts[count as usize], self.names[count as usize])
    }
}

/// Sorted three-byte codes and big-endian offsets into the compiled UTF-8 names.
/// Each entry starts with a cardinal-form mask, then NUL-terminated form names.
/// A general name, when supplied, follows the counted names.
#[derive(Clone, Copy)]
pub(super) struct CurrencyNameTable {
    pub codes: &'static str,
    pub offsets: &'static [u8],
    pub names: &'static str,
}

impl CurrencyNameTable {
    pub(super) fn get(self, code: &str) -> Option<(u8, std::str::SplitTerminator<'static, char>)> {
        let mut start = 0;
        let mut end = self.codes.len() / 3;
        while start < end {
            let middle = start + (end - start) / 2;
            let key = self.codes.as_bytes()[middle * 3..][..3].iter().copied();
            match key.cmp(code.bytes().map(|byte| byte.to_ascii_uppercase())) {
                std::cmp::Ordering::Less => start = middle + 1,
                std::cmp::Ordering::Greater => end = middle,
                std::cmp::Ordering::Equal => {
                    let offset = |index: usize| {
                        usize::from(u16::from_be_bytes([
                            self.offsets[index * 2],
                            self.offsets[index * 2 + 1],
                        ]))
                    };
                    let entry = &self.names[offset(middle)..offset(middle + 1)];
                    return Some((entry.as_bytes()[0], entry[1..].split_terminator('\0')));
                }
            }
        }
        None
    }
}
