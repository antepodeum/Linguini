//! Emit static JavaScript control flow for forms and named or inline functions.

use crate::templates::DispatchFragment as Fragment;
use linguini_codegen::Decision;
use minijinja::context;

type Tree = Decision<String, String>;

pub(super) fn body(tree: &Tree) -> String {
    statements(tree, "  ", 0)
}

fn statements(tree: &Tree, indent: &str, depth: usize) -> String {
    let (selector, arms, fallback) = match tree {
        Decision::Return(value) => return Fragment::Return.render(context! { indent, value }),
        Decision::Branch {
            selector,
            arms,
            fallback,
        } => (selector, arms, fallback.as_deref()),
    };
    if arms.is_empty() {
        return match fallback {
            Some(next) => {
                Fragment::Evaluate.render(context! { indent, selector })
                    + &statements(next, indent, depth + 1)
            }
            None => Fragment::Missing.render(context! { indent, selector }),
        };
    }

    // A missing-key error needs the original selector, which may have side effects.
    let binding;
    let mut output = String::new();
    let selector = if fallback.is_none() {
        binding = format!("__lgl_key_{depth}");
        output.push_str(&Fragment::Bind.render(context! { indent, binding, selector }));
        binding.as_str()
    } else {
        selector.as_str()
    };
    let tail = |indent: &str| match fallback {
        Some(next) => statements(next, indent, depth + 1),
        None => Fragment::Missing.render(context! { indent, selector }),
    };

    if let [arm] = arms.as_slice() {
        if let [key] = arm.keys.as_slice() {
            if let Decision::Return(value) = &arm.result {
                let statement = Fragment::Return.render(context! { indent => "", value });
                output += &Fragment::Guard
                    .render(context! { indent, selector, key, inverted => false, statement });
                output += &tail(indent);
            } else if matches!(fallback, None | Some(Decision::Return(_))) {
                let statement = tail("");
                output += &Fragment::Guard
                    .render(context! { indent, selector, key, inverted => true, statement });
                output += &statements(&arm.result, indent, depth + 1);
            } else {
                let body = statements(&arm.result, &format!("{indent}  "), depth + 1);
                output += &Fragment::If.render(context! { indent, selector, key, body });
                output += &tail(indent);
            }
            return output;
        }
    }

    let case_indent = format!("{indent}    ");
    let arms: Vec<_> = arms
        .iter()
        .map(|arm| {
            context! {
                keys => &arm.keys,
                body => statements(&arm.result, &case_indent, depth + 1),
            }
        })
        .collect();
    output
        + &Fragment::Switch
            .render(context! { indent, selector, arms, fallback => tail(&case_indent) })
}
