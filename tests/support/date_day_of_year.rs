use serde_json::{json, Value};

/// The oracle verifies that all five solar calendars produce each expected sequence.
pub fn day_of_year_corpus() -> Value {
    let data: Value =
        serde_json::from_str(include_str!("../fixtures/codegen/date-day-of-year.json")).unwrap();
    let timestamps = data["timestamps"].as_array().unwrap();
    let mut cases = Vec::new();
    for (locale, zones) in data["expected"].as_object().unwrap() {
        for (zone, widths) in zones.as_object().unwrap() {
            for (skeleton, values) in widths.as_object().unwrap() {
                let values = values.as_array().unwrap();
                assert_eq!(values.len(), timestamps.len());
                let samples: Vec<_> = timestamps.iter().zip(values).map(|(instant, expected)| {
                    json!({"input": instant["input"], "iso": instant["iso"], "expected": expected})
                }).collect();
                for calendar in data["calendars"].as_array().unwrap() {
                    cases.push(json!({"locale": locale,
                        "arguments": {"calendar": calendar, "time_zone": zone, "skeleton": skeleton},
                        "icu_pattern": skeleton, "samples": samples}));
                }
            }
        }
    }
    json!({"cases": cases})
}
