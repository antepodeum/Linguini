"""Independent local-weekday outcomes using pinned patterns and ICU 78.3."""

import argparse
import json
import subprocess
from pathlib import Path

from date_skeleton_common import read_samples

LOCALES = ["en", "en-GB", "fr", "ru", "ar-EG", "fa", "ff-Adlm", "ja", "gd", "zh",
           "en-u-fw-mon", "en-u-fw-sat", "en-US-u-rg-gbzzzz", "en-GB-u-rg-uszzzz"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exporter", default="target/date-skeleton-inputs")
    parser.add_argument("--oracle", default="target/date-skeleton-oracle")
    parser.add_argument("--output", default="tests/fixtures/codegen/date-weekdays.json")
    args = parser.parse_args()
    timestamps = json.loads(subprocess.check_output(["node", "--input-type=module", "--eval", """
const inputs=[-8640000000000000,8640000000000000,-1,0,1];
for(let day=1;day<=7;day++) inputs.push(Date.UTC(2024,0,day),Date.UTC(2024,0,day,23,45));
console.log(JSON.stringify(inputs.map(input=>({input,iso:new Date(input).toISOString()}))));
"""], text=True))
    cases = []
    records = {}
    for calendar in ["gregory", "iso8601"]:
        raw = subprocess.check_output([args.exporter, "--calendar", "gregory", *LOCALES], text=True)
        for line in raw.splitlines():
            locale, skeleton, pattern = line.split("\t")
            if skeleton == "E":
                records[locale] = pattern
        for locale in LOCALES:
            for offset in ["UTC", "+05:30", "-08:00"]:
                for skeleton in ["e", "ee", "c", "cc"]:
                    request = "".join(f"{locale}\t{skeleton}\t{sample['input']}\n" for sample in timestamps)
                    command = [args.oracle, "--calendar", calendar, "--time-zone", "Etc/UTC" if offset == "UTC" else "GMT" + offset, "E", records[locale]]
                    pattern, samples = read_samples(timestamps, subprocess.check_output(command, input=request, text=True).splitlines())
                    cases.append({"locale": locale, "arguments": {"calendar": calendar, "time_zone": offset, "skeleton": skeleton},
                                  "base_pattern": records[locale], "icu_pattern": pattern, "samples": samples})
    result = {"oracle": "ICU 78.3; pinned E patterns; local-weekday matching and numeric fields; Gregorian/ISO week conventions, fw/rg overrides and fixed offsets", "cases": cases}
    Path(args.output).write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(cases)} plans / {sum(len(case['samples']) for case in cases)} outcomes")


if __name__ == "__main__":
    main()
