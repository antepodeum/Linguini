//! Typed semantic formatting, with original text retained only for invalid recovery nodes.

use crate::{IrFormatterArgument, IrFormatterKind};
use linguini_core::formatting::{FormatError, Formatter};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrFormatter {
    value: Result<Formatter, InvalidFormatter>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct InvalidFormatter {
    kind: IrFormatterKind,
    arguments: Vec<IrFormatterArgument>,
    errors: Vec<FormatError>,
}

impl IrFormatter {
    /// Lower source spellings once. Invalid input remains available for diagnostics.
    pub fn new(kind: IrFormatterKind, arguments: Vec<IrFormatterArgument>) -> Self {
        Self {
            value: Formatter::parse(
                &kind,
                arguments
                    .iter()
                    .map(|arg| (arg.name.as_str(), arg.value.as_str())),
            )
            .map_err(|errors| InvalidFormatter {
                kind,
                arguments,
                errors,
            }),
        }
    }

    /// Construct semantic IR directly, without source parsing.
    pub fn from_options(options: Formatter) -> Self {
        Self { value: Ok(options) }
    }

    /// Fully validated options or diagnostics for a recovery node.
    pub fn options(&self) -> Result<&Formatter, &[FormatError]> {
        self.value
            .as_ref()
            .map_err(|invalid| invalid.errors.as_slice())
    }

    pub fn kind(&self) -> IrFormatterKind {
        match &self.value {
            Ok(value) => value.kind(),
            Err(invalid) => invalid.kind.clone(),
        }
    }

    /// Source serialization for bindings and recovery diagnostics, never behavior selection.
    pub fn arguments(&self) -> Vec<IrFormatterArgument> {
        match &self.value {
            Ok(value) => value
                .arguments()
                .into_iter()
                .map(|(name, value)| IrFormatterArgument { name, value })
                .collect(),
            Err(invalid) => invalid.arguments.clone(),
        }
    }
}
