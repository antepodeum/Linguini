"""Maintainer oracle: fixed date offsets, pinned patterns, and independent ICU arithmetic."""

import argparse
import json
import re
import subprocess
from pathlib import Path

from date_skeleton_common import choose_candidate, read_samples

LOCALES = ["en", "en-GB", "ru", "fr", "ar-EG", "ff-Adlm", "ja", "gd", "zh"]
OFFSETS = ["+05:30", "-08:00", "+00:45", "-00:30", "+23:59", "-23:59"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exporter", default="target/date-skeleton-inputs")
    parser.add_argument("--oracle", default="target/date-skeleton-oracle")
    parser.add_argument("--output", default="tests/fixtures/codegen/date-offsets.json")
    args = parser.parse_args()
    timestamps = json.loads(subprocess.check_output(["node", "--input-type=module", "--eval", """
const values=[-8640000000000000,8640000000000000,-1,0,1];
for(const [year,month,day,hour=0,minute=0,second=0,ms=0] of [
 [0,1,1],[1,1,1],[99,12,31,23,59],[1900,2,28,23,45],[2000,2,29,23,45],
 [2024,2,29,0,15],[2021,1,1,0,15],[2024,12,31,23,45,56,123],
 [2019,4,30,23,45],[2019,5,1,0,15],[1911,12,31,23,45],[-543,1,1,0,15]]) {
 const date=new Date(0);date.setUTCFullYear(year,month-1,day);date.setUTCHours(hour,minute,second,ms);values.push(date.getTime());
}
console.log(JSON.stringify(values.map(input=>({input,iso:new Date(input).toISOString()}))));
"""], text=True))
    cases = []
    for calendar in ["gregory", "buddhist", "roc", "japanese", "iso8601"]:
        records = {}
        for line in subprocess.check_output([args.exporter, "--calendar", "gregory" if calendar == "iso8601" else calendar, *LOCALES], text=True).splitlines():
            locale, name, pattern = line.split("\t")
            records.setdefault(locale, {})[name] = pattern
        for locale, patterns in records.items():
            requests = []
            if calendar == "gregory":
                combined = re.sub(r"\{([01])\}", lambda match: patterns["@dateFormat-full"] if match[1] == "1" else patterns["@timeFormat-long"], patterns["@dateTimeFormat-full"])
                requests.append(({"style": "full", "time_style": "long"}, ["--pattern", combined]))
                for skeleton in ["yMMM", "Hm", "mmss"]:
                    selected = choose_candidate(patterns, skeleton)
                    assert selected is not None, (locale, skeleton)
                    requests.append(({"skeleton": skeleton}, list(selected)))
            elif calendar == "iso8601":
                requests.append(({"skeleton": "yMMM"}, list(choose_candidate(patterns, "yMMM"))))
            else:
                skeleton = "GyyyyMMdd"
                selected = choose_candidate(patterns, skeleton)
                assert selected is not None, (locale, calendar)
                requests.append(({"skeleton": skeleton}, list(selected)))
            for offset in OFFSETS:
                prefix = [args.oracle, "--calendar", calendar, "--time-zone", "GMT" + offset, "--decimal", patterns["@decimal"]]
                for request, options in requests:
                    text = "".join(f"{locale}\t{request.get('skeleton', 'y')}\t{sample['input']}\n" for sample in timestamps)
                    pattern, samples = read_samples(timestamps, subprocess.check_output([*prefix, *options], input=text, text=True).splitlines())
                    cases.append({"locale": locale, "arguments": {"calendar": calendar, "time_zone": offset, **request}, "icu_pattern": pattern, "samples": samples})
                if calendar == "iso8601":
                    categories = json.loads(subprocess.check_output(["node", "--input-type=module", "--eval", "const rules=new Intl.PluralRules(process.argv[1]);console.log(JSON.stringify(Array.from({length:54},(_,value)=>rules.select(value))))", locale], text=True))
                    for skeleton, field in [("yw", "w"), ("MMMMW", "W")]:
                        text = "".join(f"{locale}\t{skeleton}\t{sample['input']}\n" for sample in timestamps)
                        weeks = subprocess.check_output([*prefix, "--pattern", field], input=text, text=True).splitlines()
                        selected = [patterns.get(skeleton + "-count-" + categories[int(line.split("\t")[1])], patterns[skeleton + "-count-other"]) for line in weeks]
                        outcomes = {pattern: read_samples(timestamps, subprocess.check_output([*prefix, "--pattern", pattern], input=text, text=True).splitlines())[1] for pattern in set(selected)}
                        cases.append({"locale": locale, "arguments": {"calendar": calendar, "time_zone": offset, "skeleton": skeleton}, "samples": [dict(outcomes[pattern][index], icu_pattern=pattern) for index, pattern in enumerate(selected)]})
    Path(args.output).write_text(json.dumps({"oracle": "ICU 78.3; pinned solar-calendar patterns and decimal symbols; fixed GMT offsets; proleptic Gregorian arithmetic", "cases": cases}, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(cases)} plans / {sum(len(case['samples']) for case in cases)} outcomes")


if __name__ == "__main__":
    main()
