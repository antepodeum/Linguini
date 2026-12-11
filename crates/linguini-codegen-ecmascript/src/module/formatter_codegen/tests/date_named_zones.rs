use super::*;

#[test]
fn zone_identifiers_are_literals_without_transition_lookups() {
    let requests = ["V", "VV", "VVV", "VVVV"].map(|skeleton| {
        request(
            IrFormatterKind::Date,
            &[("skeleton", skeleton), ("time_zone", "US/Eastern")],
        )
    });
    let source = formatter_data_declaration("en", &requests, true);
    for unused in [
        "transitionTime",
        "unixSeconds",
        "localTimestamp",
        "getTimezoneOffset",
        "Intl.",
        "Unknown Location",
        "Los Angeles",
    ] {
        assert!(!source.contains(unused), "{unused}");
    }
    let [short, long, city, location] = requests.each_ref().map(formatter_binding);
    assert_eq!(
        execute(&format!(
            r#"
{source}
console.log([{short}(0), {long}(0), {city}(0), {location}(0)].join('|'));
"#
        )),
        "usnyc|US/Eastern|New York|New York Time"
    );
}

#[test]
fn named_zone_lookups_are_shared_and_unused_lookups_are_eliminated() {
    let requests = [
        ("America/New_York", "Hm"),
        ("US/Eastern", "yMd"),
        ("Etc/GMT+5", "Hms"),
    ]
    .map(|(zone, skeleton)| {
        request(
            IrFormatterKind::Date,
            &[("skeleton", skeleton), ("time_zone", zone)],
        )
    });
    let source = formatter_data_declaration("en", &requests, true);
    assert_eq!(source.matches("const unixSeconds").count(), 1);
    assert!(source.contains("const transitionTime = timestamp / 3600000"));
    assert!(!source.contains("getTimezoneOffset"));
    assert!(!source.contains("Intl."));
    assert_eq!(source.matches("const localTimestamp").count(), 2);
    let names = requests.each_ref().map(formatter_binding);
    let [clock, date, fixed] = names;
    assert_eq!(
        execute(&format!(
            r#"
{source}
const sample = new Date('2024-03-10T07:00:00.123Z');
let reads = 0;
const timestamp = sample.getTime();
sample.getTime = () => {{ reads++; return timestamp; }};
console.log([{clock}(sample), {date}(sample), {fixed}(sample), reads].join('|'));
"#
        )),
        "03:00|3/10/2024|02:00:00|3"
    );
}
