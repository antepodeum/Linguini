use super::*;

#[test]
fn every_field_fragment_renders_valid_expressions_at_supported_widths() {
    let calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
    let dates = linguini_cldr::compiled_date_formatting("en").unwrap();
    let rules = linguini_cldr::built_in_plural_rules("en").unwrap();
    let mut expressions = Vec::new();
    for &kind in linguini_codegen::DateFieldKind::all() {
        for width in [1, 2, 3, 4, 5, 6, 8] {
            if !kind.supports_width(width, true) {
                continue;
            }
            let pattern = kind.as_symbol().to_string().repeat(width);
            let plan = if matches!(kind, Field::WeekOfYear | Field::WeekOfMonth) {
                linguini_codegen::WeekDatePlan::for_skeleton("en", &calendar, &rules, &pattern)
                    .unwrap()
                    .patterns
                    .remove(0)
            } else {
                linguini_codegen::DatePatternPlan::new("en", &pattern, &calendar).unwrap()
            };
            let compiled = super::super::project_date_parts(
                &plan,
                &dates,
                "field",
                "en",
                &mut DateTables::new(),
            );
            let [part] = compiled.parts.as_slice() else {
                panic!("{pattern}: expected one field")
            };
            let source = &part.source;
            assert!(!source.is_empty(), "{pattern}: empty expression");
            expressions.push(source.to_owned());
        }
    }
    assert!(expressions.len() > 75);
    let expressions = serde_json::to_string(&expressions).unwrap();
    assert_eq!(execute(&format!("for (const source of {expressions}) new Function('return (' + source + ');'); console.log('ok');")), "ok");
}

#[test]
fn single_numeric_date_field_substitutes_digits_directly() {
    let dates = linguini_cldr::compiled_date_formatting("ar-EG").unwrap();
    let pattern = date_parts("d", &dates, "formatDay", "ar-EG");
    let source = pattern.render("formatDay", false);
    assert!(
        source.contains(r"return String(date.getUTCDate()).replace(/\d/g, localizeDigit);"),
        "{source}"
    );
}
