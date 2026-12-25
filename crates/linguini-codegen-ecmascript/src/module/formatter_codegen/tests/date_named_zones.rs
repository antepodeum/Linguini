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
fn generic_names_drop_offset_history_and_specific_names_share_the_clock_lookup() {
    let eastern = |skeleton| {
        request(
            IrFormatterKind::Date,
            &[("skeleton", skeleton), ("time_zone", "America/New_York")],
        )
    };
    let generic = eastern("vvvv");
    let source = formatter_data_declaration("en", std::slice::from_ref(&generic), true);
    for unused in [
        "_transitions",
        "offsetSeconds",
        "getUTCFullYear",
        "Eastern Standard",
        "America_Eastern",
        "Intl.",
    ] {
        assert!(!source.contains(unused), "{unused}");
    }
    let name = formatter_binding(&generic);
    assert_eq!(
        execute(&format!(
            "{source}\nconsole.log([{name}(-1), {name}(0), {name}(1720054000000)].join('|'));"
        )),
        "New York Time|Eastern Time|Eastern Time"
    );

    let requests = ["z", "Hmszzzz"].map(eastern);
    let source = formatter_data_declaration("en", &requests, true);
    assert_eq!(source.matches("const unixSeconds").count(), 1);
    for unused in [
        "America_Eastern",
        "Eastern Time",
        "Central Standard Time",
        "Intl.",
    ] {
        assert!(!source.contains(unused), "{unused}");
    }
    let [short, long] = requests.each_ref().map(formatter_binding);
    assert_eq!(
        execute(&format!(
            r#"
{source}
console.log([1710053999999, 1710054000000].map(t => [{short}(t), {long}(t)].join('/')).join('|'));
"#
        )),
        "EST/01:59:59 Eastern Standard Time|EDT/03:00:00 Eastern Daylight Time"
    );
}

#[test]
fn generic_zone_labels_share_only_observable_changes() {
    let requests = ["vvvv", "Hmvvvv", "yMdvvvv"].map(|skeleton| {
        request(
            IrFormatterKind::Date,
            &[("skeleton", skeleton), ("time_zone", "Europe/Berlin")],
        )
    });
    let generic = formatter_data_declaration("en", &requests[..1], true);
    for unused in [
        "_offsetSeconds",
        "Europe/Paris",
        "Central European Summer",
        "Intl.",
        "_annual",
    ] {
        assert!(!generic.contains(unused), "{unused}");
    }
    let source = formatter_data_declaration("en", &requests, true);
    assert_eq!(source.matches("Central European Time (Germany)").count(), 1);
    assert_eq!(source.matches("_starts = [").count(), 1);
    let [label, clock, civil] = requests.each_ref().map(formatter_binding);
    assert_eq!(source.matches("function zoneMarchDay(").count(), 1);
    assert_eq!(
        execute(&format!(
            r#"{source}
for (const input of [0, Date.UTC(1996, 0), Date.UTC(2024, 9, 27), Date.UTC(2100, 0)]) {{
  for (const format of [{label}, {clock}, {civil}]) {{
    const date = new Date(input);
    let reads = 0;
    date.getUTCFullYear = () => {{ reads++; return Date.prototype.getUTCFullYear.call(date); }};
    const result = format(date);
    if (reads !== Number(input !== 0 || format === {civil})) throw Error(result + ': ' + reads);
    if (input === Date.UTC(1996, 0) && format === {clock}) console.log(result);
  }}
}}"#
        )),
        "01:00 Central European Time"
    );
    // At the Unix epoch Berlin had no nearby daylight-saving transition.
    assert_eq!(
        execute(&format!("{generic}\nconsole.log({label}(0));")),
        "Central European Standard Time"
    );
    assert_eq!(
        execute(&format!(
            r#"{source}
console.log([1729987200000, 1729990800000].map(t => [{label}(t), {clock}(t)].join('/')).join('|'));"#
        )),
        "Central European Time (Germany)/02:00 Central European Time (Germany)|Central European Time/02:00 Central European Time"
    );
    let local = formatter_data_declaration("de", &requests[..1], true);
    for unused in [
        "_starts",
        "_history",
        "Deutschland)",
        "_offsetSeconds",
        "getUTCFullYear",
    ] {
        assert!(!local.contains(unused), "{unused}");
    }
}

#[test]
fn partial_clocks_keep_only_observable_offset_changes() {
    let clock = |zone, skeleton| {
        request(
            IrFormatterKind::Date,
            &[("skeleton", skeleton), ("time_zone", zone)],
        )
    };
    let requests = ["s", "ms"].map(|skeleton| clock("America/New_York", skeleton));
    let source = formatter_data_declaration("en", &requests, true);
    for unused in [
        "_transitions",
        "getUTCFullYear",
        "unixSeconds",
        "startAnchor",
    ] {
        assert!(!source.contains(unused), "{unused}");
    }
    let [second, clock_ms] = requests.each_ref().map(formatter_binding);
    assert_eq!(
        execute(&format!(
            r#"
{source}
console.log([-2717650800001, -2717650800000, 1710054000000]
  .map(time => [{second}(time), {clock_ms}(time)].join('/')).join('|'));
"#
        )),
        "57/03:57|0/00:00|0/00:00"
    );

    let requests = [
        clock("Australia/Lord_Howe", "ms"),
        clock("America/New_York", "msXXX"),
    ];
    let source = formatter_data_declaration("en", &requests, true);
    let [island, labeled] = requests.each_ref().map(formatter_binding);
    assert_eq!(
        execute(&format!(
            r#"
{source}
console.log([{island}(1710054000000), {island}(1720054000000),
  {labeled}(-2717650800001), {labeled}(-2717650800000), {labeled}(1710054000000)].join('|'));
"#
        )),
        "00:00|16:40|03:57 -04:56|00:00 -05:00|00:00 -04:00"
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
let years = 0;
sample.getUTCFullYear = () => {{ years++; return 2024; }};
const timestamp = sample.getTime();
sample.getTime = () => {{ reads++; return timestamp; }};
const historic = new Date(0);
historic.getUTCFullYear = () => {{ throw Error("history needs no year"); }};
console.log([{clock}(sample), years, {date}(sample), years, {fixed}(sample), reads, {clock}(historic)].join('|'));
"#
        )),
        "03:00|1|3/10/2024|2|02:00:00|3|19:00"
    );
}
