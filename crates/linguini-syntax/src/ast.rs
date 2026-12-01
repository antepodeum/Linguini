use crate::Span;
pub use linguini_core::FormatterKind;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name {
    pub value: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocComment {
    pub text: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Parsed schema syntax tree.
///
/// File roots are parser-owned immutable views. Consumers can inspect declarations but cannot
/// replace or mutate them without reparsing validated source.
///
/// ```compile_fail
/// let mut file = linguini_syntax::parse_schema("message\n").unwrap();
/// file.declarations.clear();
/// ```
pub struct SchemaFile {
    pub(crate) declarations: Vec<SchemaDeclaration>,
    pub(crate) span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Parsed locale syntax tree.
///
/// File roots are parser-owned immutable views. Consumers can inspect declarations but cannot
/// replace or mutate them without reparsing validated source.
///
/// ```compile_fail
/// let mut file = linguini_syntax::parse_locale("message = Value\n").unwrap();
/// file.declarations.clear();
/// ```
pub struct LocaleFile {
    pub(crate) declarations: Vec<LocaleDeclaration>,
    pub(crate) span: Span,
}

impl SchemaFile {
    /// Returns parsed declarations in source order.
    pub fn declarations(&self) -> &[SchemaDeclaration] {
        &self.declarations
    }

    /// Returns span covering complete parsed file.
    pub fn span(&self) -> Span {
        self.span
    }
}

impl LocaleFile {
    /// Returns parsed declarations in source order.
    pub fn declarations(&self) -> &[LocaleDeclaration] {
        &self.declarations
    }

    /// Returns span covering complete parsed file.
    pub fn span(&self) -> Span {
        self.span
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaDeclaration {
    Enum(EnumDeclaration),
    TypeAlias(TypeAliasDeclaration),
    Message(MessageSignature),
    Group(MessageGroup),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocaleDeclaration {
    Enum(EnumDeclaration),
    Variable(VariableDeclaration),
    Form(FormDeclaration),
    Function(FunctionDeclaration),
    Message(MessageImplementation),
    Group(MessageImplementationGroup),
    Override(Box<LocaleDeclaration>),
}

impl LocaleDeclaration {
    /// Returns the complete declaration span, unwrapping an override marker.
    pub fn span(&self) -> Span {
        match self {
            Self::Enum(item) => item.span,
            Self::Variable(item) => item.span,
            Self::Form(item) => item.span,
            Self::Function(item) => item.span,
            Self::Message(item) => item.span,
            Self::Group(item) => item.span,
            Self::Override(inner) => inner.span(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnumDeclaration {
    pub docs: Vec<DocComment>,
    pub name: Name,
    pub variants: Vec<Name>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeAliasDeclaration {
    pub docs: Vec<DocComment>,
    pub name: Name,
    pub target: Name,
    pub annotations: Vec<Annotation>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageSignature {
    pub docs: Vec<DocComment>,
    pub name: Name,
    pub parameters: Vec<Parameter>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageGroup {
    pub docs: Vec<DocComment>,
    pub name: Name,
    pub messages: Vec<MessageSignature>,
    pub groups: Vec<MessageGroup>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Parameter {
    pub name: Name,
    pub ty: Name,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Annotation {
    pub kind: FormatterKind,
    pub arguments: Vec<AnnotationArgument>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnnotationArgument {
    pub name: Name,
    pub value: AnnotationValue,
    pub span: Span,
}

/// A bare formatter value, or a quoted value containing non-identifier characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AnnotationValue {
    Identifier(Name),
    String(StringLiteral),
}

impl AnnotationValue {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Identifier(value) => &value.value,
            Self::String(value) => &value.value,
        }
    }

    pub fn span(&self) -> Span {
        match self {
            Self::Identifier(value) => value.span,
            Self::String(value) => value.span,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StringLiteral {
    pub value: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormDeclaration {
    pub docs: Vec<DocComment>,
    pub name: Name,
    pub variants: Vec<FormVariant>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormVariant {
    pub name: Name,
    pub entries: Vec<FormEntry>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormEntry {
    Attribute(FormAttribute),
    Branch(MapBranch),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormAttribute {
    pub name: Name,
    /// The explicit dispatch parameter of a branch-map attribute.
    pub parameters: Vec<FunctionParameter>,
    pub value: LocaleValue,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocaleValue {
    Text(TextPattern),
    Map(Vec<MapBranch>),
    Object(Vec<FormEntry>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionDeclaration {
    pub docs: Vec<DocComment>,
    pub kind: FunctionKind,
    pub name: Name,
    pub parameters: Vec<FunctionParameter>,
    pub branches: Vec<FunctionBranch>,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FunctionKind {
    Form,
    Function,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionParameter {
    pub name: Option<Name>,
    pub ty: Name,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariableDeclaration {
    pub docs: Vec<DocComment>,
    pub name: Name,
    pub value: TextPattern,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionBranch {
    pub key: Name,
    pub value: FunctionBranchValue,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FunctionBranchValue {
    Text(TextPattern),
    Dispatch(Vec<FunctionBranch>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapBranch {
    pub keys: Vec<Name>,
    pub value: TextPattern,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageImplementation {
    pub docs: Vec<DocComment>,
    pub name: Name,
    pub value: TextPattern,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageImplementationGroup {
    pub docs: Vec<DocComment>,
    pub name: Name,
    pub messages: Vec<MessageImplementation>,
    pub groups: Vec<MessageImplementationGroup>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextPattern {
    pub parts: Vec<TextPart>,
    pub mode: TextBlockMode,
    pub span: Span,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextBlockMode {
    Inline,
    Dedented,
    Raw,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextPart {
    Text(RawText),
    Placeholder(Placeholder),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawText {
    pub value: String,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placeholder {
    pub expression: Expression,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expression {
    pub kind: ExpressionKind,
    pub path: Vec<Name>,
    pub arguments: Vec<Expression>,
    pub annotations: Vec<Annotation>,
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineFunctionInput {
    /// A trailing payload binding. The expression is evaluated once and made
    /// available to branch text under `name`, but does not add a dispatch
    /// level.
    Binding {
        name: Name,
        value: Expression,
        span: Span,
    },
    /// An unnamed selector expression. Selectors define anonymous-function
    /// dispatch order from left to right.
    Selector { value: Expression, span: Span },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExpressionKind {
    Reference,
    Call,
    /// An immediately evaluated anonymous dispatch.
    ///
    /// `inputs` contains selector expressions followed by optional named
    /// payload bindings. Branch grammar matches a named locale function.
    /// `Expression::path` and `Expression::arguments` are empty for this
    /// variant.
    InlineFunction {
        inputs: Vec<InlineFunctionInput>,
        branches: Vec<FunctionBranch>,
    },
}
