"""Maintainer oracle for static Buddhist/ROC requests using pinned calendar patterns."""

import argparse
import json
import re
import subprocess
from pathlib import Path

from date_skeleton_common import LOCALES, choose_candidate


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exporter", default="target/date-skeleton-inputs")
    parser.add_argument("--oracle", default="target/date-skeleton-oracle")
    parser.add_argument("--output", default="tests/fixtures/codegen/date-calendars.json")
    args = parser.parse_args()
    timestamps = json.loads(subprocess.check_output(["node", "--input-type=module", "--eval", """
const inputs=[[-544,1,1],[-543,1,1],[-542,1,1],[0,1,1],[1,2,3],[99,12,31],[100,1,1],
 [1911,12,31,23,59,59,999],[1912,1,1],[2000,2,29,12,34,56,123],[2021,1,1],
 [2024,1,1,0,0,0,123],[9999,12,31,23,59,59,999],[-271820,1,1],[275000,1,1]];
console.log(JSON.stringify(inputs.map(([year,month,day,hour=0,minute=0,second=0,ms=0])=>{
 const date=new Date(0);date.setUTCFullYear(year,month-1,day);date.setUTCHours(hour,minute,second,ms);
 return {input:date.getTime(),iso:date.toISOString()};
})));
"""], text=True))
    cases = []
    for calendar in ["buddhist", "roc"]:
        records = {}
        for line in subprocess.check_output([args.exporter, "--calendar", calendar, *LOCALES, "th"], text=True).splitlines():
            locale, skeleton, pattern = line.split("\t")
            records.setdefault(locale, {})[skeleton] = pattern
        for locale, patterns in records.items():
            formats = [patterns["@dateTimeFormat-" + width] for width in ["full", "long", "medium", "short"]]
            requests = []
            for style in ["full", "long", "medium", "short"]:
                requests.append(({"style": style}, ["--pattern", patterns["@dateFormat-" + style]]))
            requests.append(({"time_style": "short"}, ["--pattern", patterns["@timeFormat-short"]]))
            combined = re.sub(r"\{([01])\}", lambda match: patterns["@dateFormat-medium"] if match[1] == "1" else patterns["@timeFormat-short"], formats[2])
            requests.append(({"style": "medium", "time_style": "short"}, ["--pattern", combined]))
            for skeleton in ["Gy", "Gyy", "Gyyyy", "GyMMMMd", "GyyyyMMdd"]:
                selected = choose_candidate(patterns, skeleton)
                assert selected is not None, (calendar, locale, skeleton)
                requests.append(({"skeleton": skeleton}, list(selected)))
            date = choose_candidate(patterns, "GyyyyMMdd")
            time = choose_candidate(patterns, "Hms")
            assert date is not None and time is not None, (calendar, locale)
            requests.append(({"skeleton": "GyyyyMMddHmsSSS"}, ["--combine", *formats, *date, *time]))
            for request, options in requests:
                text = "".join(f"{locale}\t{request.get('skeleton', 'y')}\t{sample['input']}\n" for sample in timestamps)
                midnight = ["--midnight-label", patterns["@midnight"]] if "@midnight" in patterns else []
                output = subprocess.check_output([args.oracle, "--calendar", calendar, "--decimal", patterns["@decimal"], *midnight, *options], input=text, text=True)
                samples = []
                pattern = None
                for sample, line in zip(timestamps, output.splitlines(), strict=True):
                    parts = line.split("\t")
                    pattern, expected = parts[:2]
                    result = {**sample, "expected": expected}
                    if midnight and parts[2] != expected:
                        result["icu_expected"] = parts[2]
                    samples.append(result)
                cases.append({"locale": locale, "arguments": {"calendar": calendar, **request}, "icu_pattern": pattern, "samples": samples})
    Path(args.output).write_text(json.dumps({"oracle": "ICU 78.3; pinned calendar patterns/decimal symbols; optional CLDR midnight labels; proleptic solar calendars in UTC", "midnight_policy": "ICU field spans receive the pinned optional midnight label at displayed midnight; differing unmodified ICU output is retained as icu_expected.", "cases": cases}, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(cases)} plans / {sum(len(case['samples']) for case in cases)} outcomes")


if __name__ == "__main__":
    main()
