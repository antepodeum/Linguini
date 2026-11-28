//! Maintainer input exporter for the independent ICU skeleton oracle.
//! Link against a built linguini-cldr library; pass locale tags as arguments.

fn main() {
    let mut arguments = std::env::args().skip(1).peekable();
    if arguments.peek().is_some_and(|value| value == "--japanese-eras") {
        for (era, year, month, day) in linguini_cldr::japanese_era_starts() {
            println!("{era}\t{year}\t{month}\t{day}");
        }
        return;
    }
    let calendar_name = if arguments.peek().is_some_and(|value| value == "--calendar") {
        arguments.next();
        arguments.next().expect("calendar name")
    } else {
        "gregory".to_owned()
    };
    for locale in arguments {
        let dates = linguini_cldr::compiled_date_formatting(&locale).expect("pinned locale");
        let calendar = linguini_cldr::compiled_calendar_formatting(dates.locale, &calendar_name)
            .expect("pinned calendar");
        for &(skeleton, pattern) in calendar.skeletons {
            assert!(!pattern.contains(['\t', '\n', '\r']));
            println!("{locale}\t{skeleton}\t{pattern}");
        }
        for (name, widths) in [
            ("dateFormat", calendar.date_formats),
            ("timeFormat", calendar.time_formats),
            ("dateTimeFormat", calendar.date_time_formats),
        ] {
            for (width, pattern) in [
                ("full", widths.full),
                ("long", widths.long),
                ("medium", widths.medium),
                ("short", widths.short),
            ] {
                println!("{locale}\t@{name}-{width}\t{pattern}");
            }
        }
        for (index, pattern) in calendar.japanese_year_patterns.iter().enumerate() {
            println!("{locale}\t@japaneseYear-{index}\t{pattern}");
        }
        let numbers = linguini_cldr::compiled_number_formatting(&locale).expect("pinned numbers");
        println!("{locale}\t@decimal\t{}", numbers.decimal_symbol);
        if linguini_cldr::compiled_day_period_rules(&locale).is_some_and(|rules| rules.iter().any(|rule| rule.name == "midnight" && rule.at == Some(0))) {
            if let Some(label) = calendar.symbol("dayPeriods.format.abbreviated.midnight") {
                println!("{locale}\t@midnight\t{label}");
            }
        }
    }
}
