//! Project a shared calendar rule into target-independent template values.

use minijinja::{context, Value};

pub(super) fn japanese_tree(eras: &[(u16, i32, u8, u8)]) -> Value {
    if eras.len() == 1 {
        let (era, ..) = eras[0];
        return context! { era };
    }
    let middle = eras.len() / 2;
    let (_, year, month, day) = eras[middle];
    context! {
        before => year * 512 + i32::from(month - 1) * 32 + i32::from(day),
        lower => japanese_tree(&eras[..middle]),
        upper => japanese_tree(&eras[middle..]),
    }
}
