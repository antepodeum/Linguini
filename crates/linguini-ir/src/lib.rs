mod formatter;
mod lower;
mod model;
mod namespace;
mod reference;

pub use formatter::IrFormatter;
pub use linguini_core::{is_plural_intrinsic, PLURAL_TYPE_NAME};
pub use lower::{
    global_reference_cycles, lower_locale, lower_locale_typed, lower_schema, lower_schema_typed,
};
pub use model::{
    IrBranch, IrEnum, IrExpression, IrExpressionKind, IrForm, IrFormEntry, IrFormVariant,
    IrFormatterArgument, IrFormatterKind, IrFunction, IrFunctionBranch, IrFunctionBranchValue,
    IrFunctionKind, IrFunctionParameter, IrGroup, IrInlineFunctionInput, IrMessage, IrModule,
    IrModuleBuilder, IrModuleKindError, IrOrigin, IrParameter, IrSymbolConflict, IrSymbolKind,
    IrText, IrTextBlockMode, IrTextPart, IrTypeAlias, IrValue, IrVariable, LocaleIr, SchemaIr,
};
pub use namespace::{qualify_locale_module, qualify_locale_module_in_context, qualify_module};
pub use reference::{
    ensure_no_unresolved_references, validate_ir, validate_locale_origins, validate_typed_ir,
    IrReferenceError, IrRelatedError, ValidatedIr, ValidatedProjectIr, BUILTIN_PLURAL,
};

#[cfg(test)]
mod tests;
