//! Maintainer input exporter for the independent ICU skeleton oracle.
//! Link against a built linguini-cldr library; pass locale tags as arguments.

fn main() {
    for locale in std::env::args().skip(1) {
        let dates = linguini_cldr::compiled_date_formatting(&locale).expect("pinned locale");
        let calendar = linguini_cldr::compiled_calendar_formatting(dates.locale, "gregory")
            .expect("pinned Gregorian calendar");
        for &(skeleton, pattern) in calendar.skeletons {
            assert!(!pattern.contains(['\t', '\n', '\r']));
            println!("{locale}\t{skeleton}\t{pattern}");
        }
        for (width, pattern) in [
            ("full", calendar.date_time_formats.full),
            ("long", calendar.date_time_formats.long),
            ("medium", calendar.date_time_formats.medium),
            ("short", calendar.date_time_formats.short),
        ] {
            println!("{locale}\t@dateTimeFormat-{width}\t{pattern}");
        }
        let numbers = linguini_cldr::compiled_number_formatting(&locale).expect("pinned numbers");
        println!("{locale}\t@decimal\t{}", numbers.decimal_symbol);
    }
}
