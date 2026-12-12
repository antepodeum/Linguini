//! Shared primitive inputs to a leading plural dispatch and later selector calls.

use super::*;
use linguini_ir::{IrForm, IrMessage};

/// Positions of unnamed selectors which accept a preclassified category. The first
/// call is guaranteed to dispatch after its arguments have been evaluated. Later
/// selectors can be conditional. Backends must pass observable objects through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectorReuse {
    input: String,
    positions: Vec<(usize, usize)>,
}

impl SelectorReuse {
    pub fn input(&self) -> &str {
        &self.input
    }

    /// (Text part, argument) pairs in source order. The first one is eager.
    pub fn positions(&self) -> &[(usize, usize)] {
        &self.positions
    }

    /// Analyze lowered locale functions and forms before projecting physical imports.
    pub fn for_module(schema: &IrModule, locale: &IrModule) -> BTreeMap<String, Self> {
        locale
            .messages()
            .iter()
            .filter_map(|message| {
                let plan = Self::for_message(schema, locale, message)?;
                Some((message.name.clone(), plan))
            })
            .collect()
    }

    fn for_message(schema: &IrModule, locale: &IrModule, message: &IrMessage) -> Option<Self> {
        let text = message.body.as_ref()?;
        let mut calls = text
            .parts
            .iter()
            .enumerate()
            .filter_map(|(part, item)| match item {
                IrTextPart::Placeholder(expr) => Some((part, expr)),
                IrTextPart::Text(_) => None,
            });
        let (part, first) = calls.next()?;
        // Only stage plain reads. Nested calls can classify inputs of their own.
        if first.kind != IrExpressionKind::Call
            || first.arguments.is_empty()
            || !first.arguments.iter().all(is_read)
        {
            return None;
        }
        let input = direct_name(&first.arguments[0])?;
        let first_name = first.path.join(".");
        let function = locale.functions().iter().find(|f| f.name == first_name)?;
        let signature = schema.messages().iter().find(|m| m.name == message.name)?;
        if !plural_selector(function.parameters.first()?)
            || !signature.parameters.iter().any(|p| p.name == input)
        {
            return None;
        }
        let mut positions = vec![(part, 0)];
        for (part, call) in calls {
            if call.kind != IrExpressionKind::Call || is_plural_intrinsic_call(call) {
                continue;
            }
            let name = call.path.join(".");
            if let Some(function) = locale.functions().iter().find(|f| f.name == name) {
                for (index, (argument, parameter)) in
                    call.arguments.iter().zip(&function.parameters).enumerate()
                {
                    if plural_selector(parameter) && direct_name(argument) == Some(input) {
                        positions.push((part, index));
                    }
                }
            } else if direct_input(call) == Some(input)
                && plural_form(schema, locale, signature, &call.path)
            {
                positions.push((part, 0));
            }
        }
        (positions.len() > 1).then(|| Self {
            input: input.to_owned(),
            positions,
        })
    }
}

fn is_read(expression: &IrExpression) -> bool {
    expression.kind == IrExpressionKind::Reference && expression.formatters.is_empty()
}

pub(super) fn direct_name(expression: &IrExpression) -> Option<&str> {
    let [name] = expression.path.as_slice() else {
        return None;
    };
    is_read(expression).then_some(name)
}

fn plural_selector(parameter: &IrFunctionParameter) -> bool {
    parameter.name.is_none() && is_plural_intrinsic(&parameter.ty)
}

fn plural_form(
    schema: &IrModule,
    locale: &IrModule,
    signature: &IrMessage,
    path: &[String],
) -> bool {
    let Some((root, path)) = path.split_first() else {
        return false;
    };
    let Some(parameter) = signature.parameters.iter().find(|p| &p.name == root) else {
        return false;
    };
    let ty = crate::resolve_type_name(schema, &parameter.ty);
    let Some(IrForm { variants, .. }) = locale.forms().iter().find(|form| form.name == ty) else {
        return false;
    };
    !variants.is_empty()
        && variants
            .iter()
            .all(|variant| plural_entries(&variant.entries, path))
}

fn plural_entries(entries: &[IrFormEntry], path: &[String]) -> bool {
    let Some((field, tail)) = path.split_first() else {
        return entries
            .iter()
            .any(|entry| matches!(entry, IrFormEntry::Branch(_)));
    };
    entries.iter().any(|entry| {
        let IrFormEntry::Attribute {
            name,
            parameters,
            value,
        } = entry
        else {
            return false;
        };
        if field != name {
            return false;
        }
        match value {
            IrValue::Map(_) => {
                tail.is_empty() && matches!(parameters.as_slice(), [p] if plural_selector(p))
            }
            IrValue::Object(children) => plural_entries(children, tail),
            IrValue::Text(_) => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use linguini_ir::{lower_locale, lower_schema};
    use linguini_syntax::{parse_locale, parse_schema};

    #[test]
    fn only_eager_inputs_and_unnamed_consumers_share_a_category() {
        let schema = lower_schema(
            &parse_schema("enum Item { apple }\ntype Fruit = Item\nroot(n: Number, item: Fruit)\n")
                .unwrap(),
        );
        const DECLARATIONS: &str = "fn A(Plural) { one => One
 _ => More
}
fn B(Item, Plural) { apple { one => One
 _ => Many
 }
 _ => Missing
}
fn Echo(value: Plural) { _ => {value}
}
impl Item { apple {
 form nom(Plural) { one => One
 _ => Many
 }
 form payload(value: Plural) { _ => {value}
 }
 one => One
 _ => Many
} }
";
        for (body, expected) in [
            ("{A(n)}{item.nom(n)}{item(n)}", vec![(0, 0), (1, 0), (2, 0)]),
            (
                "{A(n)}{B(item, n)}{Echo(n)}{item.payload(n)}{n}",
                vec![(0, 0), (1, 1)],
            ),
            ("{B(item, n)}{A(n)}", vec![]),
            ("{A(n)}{Echo(n)}{item.payload(n)}", vec![]),
            ("{item.nom(n)}{A(n)}", vec![]),
            ("{n}{A(n)}{item.nom(n)}", vec![]),
        ] {
            let source = format!("{DECLARATIONS}root = {body}\n");
            let locale = lower_locale(&parse_locale(&source).unwrap());
            let plans = SelectorReuse::for_module(&schema, &locale);
            assert_eq!(
                plans.get("root").map_or(&[][..], SelectorReuse::positions),
                expected,
                "{body}"
            );
        }
    }
}
