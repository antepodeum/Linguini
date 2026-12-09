use super::*;

#[test]
fn milliseconds_of_day_reuses_shifted_clock_fields_in_a_combined_pattern() {
    let offsets = [
        ("UTC", "23:59:59.999|86399999"),
        ("+05:30", "05:29:59.999|19799999"),
        ("-03:30", "20:29:59.999|73799999"),
    ];
    let calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
    let dates = linguini_cldr::compiled_date_formatting("en").unwrap();
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for (zone, expected) in offsets {
        let request = request(
            IrFormatterKind::Date,
            &[("skeleton", "AAAAAAAA"), ("time_zone", zone)],
        );
        let helpers = formatter_data_declaration("en", &[request], false);
        let plan = linguini_codegen::DatePatternPlan::with_utc_offset(
            "en",
            "HH:mm:ss.SSS'|'AAAAAAAA",
            &calendar,
            linguini_core::UtcOffset::parse(zone).unwrap(),
        )
        .unwrap();
        let (source, _) = super::super::generated_date_request(
            "en",
            &dates,
            &DateFormatterPlan::Pattern(plan),
            "formatCombined",
            false,
            &mut DateTables::new(),
        );
        for field in [
            "getUTCHours",
            "getUTCMinutes",
            "getUTCSeconds",
            "getUTCMilliseconds",
        ] {
            assert_eq!(source.matches(field).count(), 1, "{zone}/{field}");
        }
        for unused in [
            "Intl.",
            "getUTCFullYear",
            "getUTCMonth",
            "getUTCDate",
            "weekday",
            "plural",
        ] {
            assert!(!source.contains(unused), "{zone}/{unused}");
        }
        script.push_str(&format!(
            "{{
{helpers}
{source}
assert.equal(formatCombined(-1), {expected:?});
assert.equal(formatCombined('1969-12-31T23:59:59.999Z'), {expected:?});
assert.equal(formatCombined(new Date(-1)), {expected:?});
assert.throws(() => formatCombined(new Date(NaN)), RangeError);
}}\n"
        ));
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}
