"""Independent ICU ordinal-day widths across solar calendars and fixed offsets."""

import argparse
import json
import subprocess
from pathlib import Path

from date_skeleton_common import read_samples


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--oracle", default="target/date-skeleton-oracle")
    parser.add_argument("--output", default="tests/fixtures/codegen/date-day-of-year.json")
    args = parser.parse_args()
    timestamps = json.loads(subprocess.check_output([
        "node", "--input-type=module", "--eval", """
const values=[-8640000000000000,8640000000000000];
for(const [year,month,day,hour=0,minute=0] of [
 [0,0,1],[0,1,28,23,45],[0,1,29],[0,2,1],[-100,1,28],[-100,2,1],[-400,1,29],
 [1900,1,28,23,45],[1900,2,1],[2000,1,29],[2000,2,1],
 [2019,3,30,23,45],[2019,4,1],[2023,11,31,23,45],[2024,0,1],
 [2024,1,29],[2024,2,1],[2024,11,31,23,45]]) {
 const date=new Date(0);date.setUTCFullYear(year,month,day);date.setUTCHours(hour,minute,0,0);
 values.push(date.getTime());
}
console.log(JSON.stringify(values.map(input=>({input,iso:new Date(input).toISOString()}))));
"""], text=True))
    expected = {}
    calendars = ["gregory", "iso8601", "buddhist", "roc", "japanese"]
    for locale in ["en", "ru", "ar-EG", "ff-Adlm", "ccp"]:
        for calendar in calendars:
            for offset in ["UTC", "+05:30", "-08:00"]:
                for skeleton in ["D", "DD", "DDD"]:
                    text = "".join(f"{locale}\t{skeleton}\t{sample['input']}\n" for sample in timestamps)
                    lines = subprocess.check_output([
                        args.oracle, "--calendar", calendar, "--time-zone",
                        "Etc/UTC" if offset == "UTC" else "GMT" + offset,
                    ], input=text, text=True).splitlines()
                    pattern, samples = read_samples(timestamps, lines)
                    assert pattern == skeleton, (locale, calendar, skeleton, pattern)
                    values = [sample["expected"] for sample in samples]
                    layouts = expected.setdefault(locale, {}).setdefault(offset, {})
                    if layouts.setdefault(skeleton, values) != values:
                        raise ValueError(f"{locale}/{calendar}/{offset}/{skeleton}: calendar-specific ordinal")
    Path(args.output).write_text(json.dumps({
        "oracle": "ICU 78.3",
        "calendars": calendars,
        "timestamps": timestamps,
        "expected": expected,
    }, ensure_ascii=False, indent=2) + "\n")


if __name__ == "__main__":
    main()
