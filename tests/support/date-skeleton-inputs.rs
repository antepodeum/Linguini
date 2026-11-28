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
    }
}
