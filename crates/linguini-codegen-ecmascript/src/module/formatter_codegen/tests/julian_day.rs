use super::*;

#[test]
fn julian_day_emits_one_validated_timestamp_and_no_unused_calendar_fields() {
    let locale = "en";
    let dates = linguini_cldr::compiled_date_formatting(locale).unwrap();
    let calendar = linguini_cldr::compiled_calendar_formatting(locale, "gregory").unwrap();
    let request = request(
        IrFormatterKind::Date,
        &[("skeleton", "g"), ("time_zone", "-08:00")],
    );
    let selected = DateFormatterPlan::for_request(locale, &dates, &request);
    let DateFormatterPlan::Pattern(ref expected_plan) = selected else {
        panic!("Julian day should compile as a simple date pattern");
    };
    for policy in ["iso8601", "buddhist", "roc", "japanese"] {
        let calendar = linguini_cldr::compiled_calendar_formatting(locale, policy).unwrap();
        let plan = linguini_codegen::DatePatternPlan::with_utc_offset(
            locale,
            "g",
            &calendar,
            linguini_core::UtcOffset::parse("-08:00").unwrap(),
        )
        .unwrap();
        assert_eq!(&plan, expected_plan, "{policy}");
    }

    let helpers = formatter_data_declaration(locale, &[request], false);
    let (standalone, _) = super::super::generated_date_request(
        locale,
        &dates,
        &selected,
        "formatJulian",
        false,
        &mut DateTables::new(),
    );
    assert!(!helpers.contains("function coerceDate("));
    assert!(!helpers.contains("function padNumber("));
    assert_eq!(helpers.matches(".getTime()").count(), 1);
    assert!(!standalone.contains("getUTC"));
    assert!(!standalone.contains("Intl"));

    let combined = linguini_codegen::DatePatternPlan::with_utc_offset(
        locale,
        "g'|'u'-'MM'-'dd",
        &calendar,
        linguini_core::UtcOffset::parse("-08:00").unwrap(),
    )
    .unwrap();
    let regular = super::request(
        IrFormatterKind::Date,
        &[("skeleton", "yMMdd"), ("time_zone", "-08:00")],
    );
    let selected = super::request(
        IrFormatterKind::Date,
        &[("skeleton", "ggggggggg"), ("time_zone", "-08:00")],
    );
    let helpers_mixed = formatter_data_declaration(locale, &[selected, regular], false);
    let (combined, _) = super::super::generated_date_request(
        locale,
        &dates,
        &DateFormatterPlan::Pattern(combined),
        "formatCombined",
        false,
        &mut DateTables::new(),
    );
    assert_eq!(helpers_mixed.matches("function readDateInput(").count(), 1);
    assert_eq!(helpers_mixed.matches("function coerceDate(").count(), 1);
    assert_eq!(combined.matches("dateTimestamp(date)").count(), 1);
    let script = format!(
        "import assert from 'node:assert/strict';
{helpers_mixed}
{standalone}
{combined}
let reads = 0;
class SuppliedDate extends Date {{
  getTime() {{reads++;return super.getTime();}}
}}
assert.equal(formatJulian(new SuppliedDate(0)), '2440587');
assert.equal(reads, 1);
assert.equal(formatCombined(new SuppliedDate(0)), '2440587|1969-12-31');
assert.equal(reads, 2);
for (const value of ['1970-01-01', '1970-01-01T04:30:00+04:30', 0]) {{
  assert.equal(formatJulian(value), '2440587');
  assert.equal(formatCombined(value), '2440587|1969-12-31');
}}
assert.equal(formatJulian(28800000), '2440588');
assert.throws(() => formatJulian(new Date(NaN)), RangeError);
assert.throws(() => formatJulian('2023-02-29'), RangeError);
console.log('ok');"
    );
    assert_eq!(execute(&script), "ok");
}
