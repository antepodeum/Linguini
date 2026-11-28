use super::*;

#[test]
fn traditional_chinese_periods_execute_language_rules_with_localized_symbols() {
    for locale in ["zh-Hant", "zh-TW"] {
        let dates = linguini_cldr::compiled_date_formatting(locale).unwrap();
        let compiled = date_parts("h:mm B", &dates, "formatPeriod", locale);
        let source = crate::templates::render(
            "formatters/date",
            minijinja::context! { name => "formatPeriod", exported => false, parts => compiled.parts, tables => compiled.tables, periods => compiled.periods, clock => compiled.clock, digits => dates.digits, localize_result => compiled.localize_result },
        );
        let mut script = format!("{source}{}", date_formatter_helpers(true));
        for (time, expected) in [
            ("00:00", "12:00 午夜"),
            ("00:01", "12:01 凌晨"),
            ("04:59", "4:59 凌晨"),
            ("05:00", "5:00 清晨"),
            ("08:00", "8:00 上午"),
            ("12:00", "12:00 中午"),
            ("13:00", "1:00 下午"),
            ("19:00", "7:00 晚上"),
            ("23:59", "11:59 晚上"),
        ] {
            script.push_str(&format!("if(formatPeriod('2024-01-01T{time}:00Z')!=={expected:?})throw Error('{locale}/{time}');\n"));
        }
        script.push_str("console.log('ok');\n");
        assert_eq!(execute(&script), "ok");
    }
}
