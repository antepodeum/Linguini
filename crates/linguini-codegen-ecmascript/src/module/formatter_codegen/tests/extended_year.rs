use super::*;

#[test]
fn extended_year_shares_the_civil_year_with_era_and_ordinal_fields() {
    let offsets = [("UTC", "-001|2 BC|001"), ("-03:30", "-002|3 BC|365")];
    let calendar = linguini_cldr::compiled_calendar_formatting("en", "gregory").unwrap();
    let dates = linguini_cldr::compiled_date_formatting("en").unwrap();
    let mut script = String::from("import assert from 'node:assert/strict';\n");
    for (zone, expected) in offsets {
        let request = request(
            IrFormatterKind::Date,
            &[("skeleton", "DDD"), ("time_zone", zone)],
        );
        let helpers = formatter_data_declaration("en", &[request], false);
        let plan = linguini_codegen::DatePatternPlan::with_utc_offset(
            "en",
            "uuu'|'y G'|'DDD",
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
        assert_eq!(source.matches("getUTCFullYear").count(), 1, "{zone}");
        script.push_str(&format!(
            "{{
{helpers}
{source}
for (const value of [-62198755200000, '-000001-01-01', new Date(-62198755200000)]) {{
  assert.equal(formatCombined(value), {expected:?});
}}
}}\n"
        ));
    }
    script.push_str("console.log('ok');\n");
    assert_eq!(execute(&script), "ok");
}
