//! Exact statically used formatter requests, independent of runtime syntax.

use linguini_core::TypeKind;
use linguini_ir::{
    IrExpression, IrExpressionKind, IrFormEntry, IrFormatter, IrFormatterKind, IrFunctionBranch,
    IrFunctionBranchValue, IrInlineFunctionInput, IrMessage, IrModule, IrText, IrTextPart, IrValue,
};
use std::collections::{BTreeMap, BTreeSet};

/// A canonical formatter request. Argument order never changes its identity;
/// Equivalent static options and currency code spellings share requests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatterRequest {
    formatter: IrFormatter,
    arguments: Vec<linguini_ir::IrFormatterArgument>,
}

impl FormatterRequest {
    pub fn new(formatter: &IrFormatter) -> Self {
        use linguini_core::formatting::{CurrencyUsage, Formatter};
        let formatter = match formatter.options() {
            Ok(Formatter::Currency(options))
                if options.usage == CurrencyUsage::Cash
                    && linguini_cldr::compiled_currency_fraction(options.code.as_str())
                        .is_some_and(|fraction| {
                            fraction.cash_digits == fraction.digits
                                && fraction.cash_rounding == fraction.rounding
                        }) =>
            {
                let mut options = *options;
                options.usage = CurrencyUsage::Standard;
                IrFormatter::from_options(Formatter::Currency(options))
            }
            _ => formatter.clone(),
        };
        let mut arguments = formatter.arguments();
        arguments.sort_by(|left, right| left.name.cmp(&right.name));
        Self {
            formatter,
            arguments,
        }
    }

    /// Immutable canonical formatter; its identity and serialized naming stay consistent.
    pub fn formatter(&self) -> &IrFormatter {
        &self.formatter
    }

    /// Typed semantic selection; callers must validate recovery IR before emission.
    pub fn options(&self) -> &linguini_core::formatting::Formatter {
        self.formatter()
            .options()
            .expect("validated formatter request")
    }

    /// Stable, collision-free key for backend bindings and deduplication.
    pub fn key(&self) -> String {
        let mut key = match &self.formatter().kind() {
            IrFormatterKind::Number => "number".to_owned(),
            IrFormatterKind::Currency => "currency".to_owned(),
            IrFormatterKind::Date => "date".to_owned(),
            IrFormatterKind::Unknown(name) => name.clone(),
        };
        for argument in &self.arguments {
            for part in [&argument.name, &argument.value] {
                key.push('_');
                for byte in part.bytes() {
                    use std::fmt::Write;
                    write!(key, "{byte:02x}").expect("writing to a string cannot fail");
                }
            }
        }
        key
    }

    pub fn argument(&self, name: &str) -> Option<&str> {
        self.arguments
            .iter()
            .find(|item| item.name == name)
            .map(|item| item.value.as_str())
    }
}

/// Resolve automatic formatting through schema aliases, stopping at the first explicit chain.
pub fn default_type_formatters(schema: &IrModule, ty: &str) -> Option<Vec<IrFormatter>> {
    let mut current = ty;
    let mut visited = BTreeSet::new();
    loop {
        if !visited.insert(current) {
            return None;
        }
        if let Some(alias) = schema
            .type_aliases()
            .iter()
            .find(|alias| alias.name == current)
        {
            if !alias.formatters.is_empty() {
                return Some(alias.formatters.clone());
            }
            current = &alias.target;
        } else {
            return Some(vec![IrFormatter::new(
                TypeKind::from_name(current)?.default_formatter()?,
                vec![],
            )]);
        }
    }
}

pub fn parameter_formatters(
    schema: &IrModule,
    signature: &IrMessage,
) -> BTreeMap<String, Vec<IrFormatter>> {
    signature
        .parameters
        .iter()
        .filter_map(|parameter| {
            default_type_formatters(schema, &parameter.ty)
                .map(|formatters| (parameter.name.clone(), formatters))
        })
        .collect()
}

/// Collect only requests that the implementation executes. Unused aliases and parameters do
/// not demand runtime code; an explicit formatter overrides automatic formatting.
pub fn formatter_requests(schema: &IrModule, locale: &IrModule) -> Vec<FormatterRequest> {
    let mut collector = Collector::default();
    let empty = BTreeMap::new();
    for variable in locale.variables() {
        collector.text(&variable.value, &empty);
    }
    for message in locale.messages() {
        if let Some(body) = &message.body {
            let defaults = schema
                .messages()
                .iter()
                .find(|item| item.name == message.name)
                .map(|signature| parameter_formatters(schema, signature))
                .unwrap_or_default();
            collector.text(body, &defaults);
        }
    }
    for form in locale.forms() {
        for variant in &form.variants {
            for entry in &variant.entries {
                collector.entry(entry);
            }
        }
    }
    for function in locale.functions() {
        collector.branches(&function.branches, &empty);
    }
    collector.requests.into_values().collect()
}

#[derive(Default)]
struct Collector {
    requests: BTreeMap<String, FormatterRequest>,
}
impl Collector {
    fn text(&mut self, text: &IrText, defaults: &BTreeMap<String, Vec<IrFormatter>>) {
        for part in &text.parts {
            if let IrTextPart::Placeholder(expression) = part {
                if expression.formatters.is_empty()
                    && expression.kind == IrExpressionKind::Reference
                {
                    if let Some(formatters) =
                        expression.path.first().and_then(|name| defaults.get(name))
                    {
                        self.record(formatters);
                    }
                }
                self.value(expression, defaults);
            }
        }
    }
    fn record(&mut self, formatters: &[IrFormatter]) {
        for formatter in formatters {
            if !matches!(formatter.kind(), IrFormatterKind::Unknown(_)) {
                let request = FormatterRequest::new(formatter);
                self.requests.insert(request.key(), request);
            }
        }
    }
    fn value(&mut self, expression: &IrExpression, defaults: &BTreeMap<String, Vec<IrFormatter>>) {
        self.record(&expression.formatters);
        for argument in &expression.arguments {
            self.value(argument, defaults);
        }
        if let IrExpressionKind::InlineFunction { inputs, branches } = &expression.kind {
            let mut branch_defaults = defaults.clone();
            for input in inputs {
                let value = match input {
                    IrInlineFunctionInput::Binding { name, value, .. } => {
                        // Mirrors the lexical alias inheritance of an inline binding. Inputs
                        // are evaluated in the outer scope, before any branch is selected.
                        branch_defaults.remove(name);
                        if value.formatters.is_empty()
                            && value.kind == IrExpressionKind::Reference
                            && value.path.len() == 1
                        {
                            if let Some(formatters) = defaults.get(&value.path[0]) {
                                branch_defaults.insert(name.clone(), formatters.clone());
                            }
                        }
                        value
                    }
                    IrInlineFunctionInput::Selector { value, .. } => value,
                };
                self.value(value, defaults);
            }
            self.branches(branches, &branch_defaults);
        }
    }
    fn branches(
        &mut self,
        branches: &[IrFunctionBranch],
        defaults: &BTreeMap<String, Vec<IrFormatter>>,
    ) {
        for branch in branches {
            match &branch.value {
                IrFunctionBranchValue::Text(text) => self.text(text, defaults),
                IrFunctionBranchValue::Dispatch(branches) => self.branches(branches, defaults),
            }
        }
    }
    fn entry(&mut self, entry: &IrFormEntry) {
        let empty = BTreeMap::new();
        match entry {
            IrFormEntry::Branch(branch) => self.text(&branch.value, &empty),
            IrFormEntry::Attribute { value, .. } => match value {
                IrValue::Text(text) => self.text(text, &empty),
                IrValue::Map(branches) => {
                    for branch in branches {
                        self.text(&branch.value, &empty);
                    }
                }
                IrValue::Object(entries) => {
                    for entry in entries {
                        self.entry(entry);
                    }
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use linguini_ir::{lower_locale, lower_schema};
    use linguini_syntax::{parse_locale, parse_schema};

    #[test]
    fn collects_executed_requests_with_alias_overrides_and_inline_shadowing() {
        let schema = lower_schema(&parse_schema("type Unused = Date @date(style = \"full\")\ntype Price = Decimal @currency(code = \"EUR\")\nsummary(price: Price, unused: Date)\n").expect("schema"));
        let locale = lower_locale(&parse_locale("summary = {price @number} {fn(copy: price) { _ => {copy} }} {fn(price: price) { _ => {price @number} }}\n").expect("locale"));
        let requests = formatter_requests(&schema, &locale);
        assert_eq!(requests.len(), 2);
        assert!(requests
            .iter()
            .any(|request| request.formatter().kind() == IrFormatterKind::Number));
        assert!(requests.iter().any(|request| request.formatter().kind()
            == IrFormatterKind::Currency
            && request.argument("code") == Some("EUR")));
        assert!(!requests
            .iter()
            .any(|request| request.formatter().kind() == IrFormatterKind::Date));
    }

    #[test]
    fn explicit_decimal_styles_share_the_default_request_without_erasing_percent() {
        let schema = lower_schema(
            &parse_schema(
                "type Ratio = Decimal @number(style = \"percent\")\nmessage(value: Ratio)\n",
            )
            .unwrap(),
        );
        let locale = lower_locale(&parse_locale("message = {value} {value @number} {value @number(style = \"decimal\")} {value @number(style = \"percent\")}\n").unwrap());
        let requests = formatter_requests(&schema, &locale);
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[0].formatter().kind(), IrFormatterKind::Number);
        assert_eq!(requests[0].key(), "number");
        assert_eq!(requests[0].argument("style"), None);
        assert_eq!(requests[1].argument("style"), Some("percent"));
        assert_ne!(requests[0].key(), requests[1].key());
    }

    #[test]
    fn explicit_symbol_display_shares_the_default_currency_request() {
        let schema=lower_schema(&parse_schema("type Money = Decimal @currency(code = \"USD\", display = \"code\")\nmessage(value: Money)\n").unwrap());
        let locale=lower_locale(&parse_locale("message = {value} {value @currency(code = \"USD\")} {value @currency(display = \"symbol\", code = \"USD\")}\n").unwrap());
        let requests = formatter_requests(&schema, &locale);
        assert_eq!(requests.len(), 2);
        assert!(requests
            .iter()
            .all(|request| request.formatter().kind() == IrFormatterKind::Currency));
        assert_eq!(
            requests
                .iter()
                .filter(|request| request.argument("display").is_none())
                .count(),
            1
        );
        assert_eq!(
            requests
                .iter()
                .filter(|request| request.argument("display") == Some("code"))
                .count(),
            1
        );
    }

    #[test]
    fn date_only_medium_shares_default_without_erasing_time_or_invalid_arguments() {
        let request = |arguments: &[(&str, &str)]| {
            FormatterRequest::new(&IrFormatter::new(
                IrFormatterKind::Date,
                arguments
                    .iter()
                    .map(|(name, value)| linguini_ir::IrFormatterArgument {
                        name: (*name).into(),
                        value: (*value).into(),
                    })
                    .collect(),
            ))
        };
        let default = request(&[]);
        let medium = request(&[("style", "medium")]);
        assert_eq!(default, medium);
        for calendar in ["gregory", "gregorian"] {
            assert_eq!(default, request(&[("calendar", calendar)]));
            assert_eq!(
                default,
                request(&[("calendar", calendar), ("style", "medium")])
            );
        }
        for calendar in ["buddhist", "roc"] {
            assert_eq!(
                request(&[("calendar", calendar)]),
                request(&[("calendar", calendar), ("style", "medium")])
            );
            assert_ne!(default, request(&[("calendar", calendar)]));
        }
        let duplicate = request(&[("calendar", "gregory"), ("calendar", "gregorian")]);
        assert_eq!(duplicate.formatter().arguments().len(), 2);
        for arguments in [
            vec![("style", "medium"), ("time_style", "short")],
            vec![("style", "medium"), ("skeleton", "yMd")],
            vec![("style", "medium"), ("style", "short")],
            vec![("style", "medium"), ("unknown", "ignored")],
        ] {
            let retained = request(&arguments);
            assert_eq!(retained.formatter().arguments().len(), arguments.len());
            assert_ne!(retained.key(), default.key());
        }
        let mut locales = BTreeSet::new();
        for locale in linguini_cldr::locale_resolution_candidates() {
            let Some(dates) = linguini_cldr::compiled_date_formatting(locale) else {
                continue;
            };
            if !locales.insert(dates.locale) {
                continue;
            }
            assert_eq!(
                crate::date_request_pattern(&dates, &default).unwrap(),
                dates.date_formats.medium,
                "{locale}"
            );
            assert!(matches!(
                crate::date_request_pattern(
                    &dates,
                    &request(&[("style", "medium"), ("skeleton", "yMd")])
                ),
                Err(crate::DatePatternError::InvalidOptions { .. })
            ));
            let date_time = request(&[("style", "medium"), ("time_style", "short")]);
            let time = request(&[("time_style", "short")]);
            assert_ne!(date_time.key(), time.key());
            assert_ne!(
                crate::date_request_pattern(&dates, &date_time).unwrap(),
                crate::date_request_pattern(&dates, &time).unwrap(),
                "{locale}"
            );
        }
        assert_eq!(locales.len(), 765);
    }

    #[test]
    fn canonical_keys_preserve_distinct_argument_boundaries() {
        let request = |arguments: &[(&str, &str)]| {
            FormatterRequest::new(&IrFormatter::new(
                IrFormatterKind::Date,
                arguments
                    .iter()
                    .map(|(name, value)| linguini_ir::IrFormatterArgument {
                        name: (*name).into(),
                        value: (*value).into(),
                    })
                    .collect(),
            ))
        };
        assert_eq!(
            request(&[("style", "short"), ("time_style", "long")]).key(),
            request(&[("time_style", "long"), ("style", "short")]).key()
        );
        assert_ne!(request(&[("ab", "c")]).key(), request(&[("a", "bc")]).key());
    }

    #[test]
    fn equivalent_cash_and_explicit_standard_requests_share_the_default() {
        let request = |code: &str, usage: Option<&str>| {
            let mut arguments = vec![linguini_ir::IrFormatterArgument {
                name: "code".into(),
                value: code.into(),
            }];
            if let Some(usage) = usage {
                arguments.push(linguini_ir::IrFormatterArgument {
                    name: "usage".into(),
                    value: usage.into(),
                });
            }
            FormatterRequest::new(&IrFormatter::new(IrFormatterKind::Currency, arguments))
        };
        for code in ["USD", "JPY", "BHD", "ZZZ"] {
            assert_eq!(request(code, None), request(code, Some("standard")));
            assert_eq!(request(code, None), request(code, Some("cash")));
        }
        for code in ["CHF", "CAD", "DKK", "CZK"] {
            assert_eq!(request(code, None), request(code, Some("standard")));
            assert_ne!(request(code, None), request(code, Some("cash")));
        }
        assert_eq!(
            request("CHF", Some("invalid")).argument("usage"),
            Some("invalid")
        );
        assert!(crate::NumberFormatPlan::parse_currency_with_usage(
            "en", "CHF", false, "symbol", "invalid"
        )
        .is_none());
        let mut arguments = request("CHF", Some("cash")).formatter().arguments();
        arguments.push(linguini_ir::IrFormatterArgument {
            name: "usage".into(),
            value: "standard".into(),
        });
        assert_eq!(
            FormatterRequest::new(&IrFormatter::new(IrFormatterKind::Currency, arguments))
                .formatter()
                .arguments()
                .iter()
                .filter(|argument| argument.name == "usage")
                .count(),
            2
        );
    }

    #[test]
    fn currency_request_collection_folds_spellings_without_erasing_distinct_options() {
        let schema = lower_schema(
            &parse_schema(
                "type Price = Decimal @currency(code = \"usd\")\nmessage(value: Price)\n",
            )
            .unwrap(),
        );
        let locale = lower_locale(&parse_locale("message = {value} {value @currency(code = \"USD\", accounting = \"false\")} {value @currency(code = \"uSd\", usage = \"cash\")} {value @currency(code = \"USD\", accounting = \"true\")} {value @currency(code = \"usd\", display = \"code\")} {value @currency(code = \"chf\", usage = \"cash\")} {value @currency(code = \"CHF\")}\n").unwrap());
        let requests = formatter_requests(&schema, &locale);
        assert_eq!(requests.len(), 5);
        assert_eq!(
            requests
                .iter()
                .filter(|request| request.argument("accounting") == Some("true"))
                .count(),
            1
        );
        assert_eq!(
            requests
                .iter()
                .filter(|request| request.argument("display") == Some("code"))
                .count(),
            1
        );
        assert_eq!(
            requests
                .iter()
                .filter(|request| request.argument("code") == Some("CHF"))
                .count(),
            2
        );
        assert!(requests
            .iter()
            .all(|request| request.argument("accounting") != Some("false")));
        assert!(requests
            .iter()
            .all(|request| matches!(request.argument("code"), Some("USD" | "CHF"))));
    }
}

#[cfg(test)]
mod offset_tests {
    use super::*;

    #[test]
    fn zero_offsets_share_the_default_but_invalid_and_duplicate_options_survive() {
        let formatter = |values: &[&str]| {
            IrFormatter::new(
                IrFormatterKind::Date,
                values
                    .iter()
                    .map(|value| linguini_ir::IrFormatterArgument {
                        name: "time_zone".into(),
                        value: (*value).into(),
                    })
                    .collect(),
            )
        };
        let default = FormatterRequest::new(&formatter(&[]));
        for zero in ["UTC", "+00:00", "-00:00"] {
            assert_eq!(FormatterRequest::new(&formatter(&[zero])), default);
        }
        for other in ["+05:30", "America/New_York", "+24:00"] {
            assert_ne!(FormatterRequest::new(&formatter(&[other])), default);
        }
        assert_eq!(
            FormatterRequest::new(&formatter(&["UTC", "+00:00"]))
                .formatter()
                .arguments()
                .len(),
            2
        );
    }
    #[test]
    fn date_only_medium_retains_one_canonical_request_with_offset_and_calendar() {
        let mut formatter = IrFormatter::new(
            IrFormatterKind::Date,
            vec![
                linguini_ir::IrFormatterArgument {
                    name: "calendar".into(),
                    value: "buddhist".into(),
                },
                linguini_ir::IrFormatterArgument {
                    name: "time_zone".into(),
                    value: "+05:30".into(),
                },
            ],
        );
        let implicit = FormatterRequest::new(&formatter);
        let mut arguments = formatter.arguments();
        arguments.push(linguini_ir::IrFormatterArgument {
            name: "style".into(),
            value: "medium".into(),
        });
        formatter = IrFormatter::new(IrFormatterKind::Date, arguments.clone());
        assert_eq!(FormatterRequest::new(&formatter), implicit);
        arguments.push(linguini_ir::IrFormatterArgument {
            name: "time_zone".into(),
            value: "+05:30".into(),
        });
        assert_eq!(
            FormatterRequest::new(&IrFormatter::new(IrFormatterKind::Date, arguments))
                .formatter()
                .arguments()
                .len(),
            4
        );
    }
}
