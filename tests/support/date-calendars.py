"""Maintainer oracle for static solar-calendar requests using pinned calendar patterns."""

import argparse
import json
import re
import subprocess
from pathlib import Path

from date_skeleton_common import LOCALES, choose_candidate


def oracle_output(args, locale, calendar, timestamps, options, skeleton="y"):
    text = "".join(f"{locale}\t{skeleton}\t{sample['input']}\n" for sample in timestamps)
    return subprocess.check_output(
        [args.oracle, "--calendar", calendar, *options], input=text, text=True
    ).splitlines()


def read_samples(timestamps, output):
    samples = []
    pattern = None
    for sample, line in zip(timestamps, output, strict=True):
        pattern, expected, *raw = line.split("\t")
        result = {**sample, "expected": expected}
        if raw and raw[0] != expected:
            result["icu_expected"] = raw[0]
        samples.append(result)
    return pattern, samples


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exporter", default="target/date-skeleton-inputs")
    parser.add_argument("--oracle", default="target/date-skeleton-oracle")
    parser.add_argument("--output", default="tests/fixtures/codegen/date-calendars.json")
    parser.add_argument("--calendars", nargs="+", default=["buddhist", "roc"])
    parser.add_argument("--locales", nargs="+", default=[*LOCALES, "th"])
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
    if "iso8601" in args.calendars:
        timestamps.extend(json.loads(subprocess.check_output(["node", "--input-type=module", "--eval", """
const values=[-8640000000000000,8640000000000000];
for(const year of [2015,2016,2020,2021,2022,2024])for(const [month,day] of [[0,1],[0,3],[0,4],[11,29],[11,31]])values.push(Date.UTC(year,month,day));
console.log(JSON.stringify(values.map(input=>({input,iso:new Date(input).toISOString()}))));
"""], text=True)))
    cases = []
    for calendar in args.calendars:
        records = {}
        for line in subprocess.check_output([args.exporter, "--calendar", "gregory" if calendar == "iso8601" else calendar, *args.locales], text=True).splitlines():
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
            for skeleton in (["yMMM", "yyyyMMdd", "yMMMMd"] if calendar == "iso8601" else ["Gy", "Gyy", "Gyyyy", "GyMMMMd", "GyyyyMMdd"]):
                selected = choose_candidate(patterns, skeleton)
                assert selected is not None, (calendar, locale, skeleton)
                requests.append(({"skeleton": skeleton}, list(selected)))
            date_skeleton = "yyyyMMdd" if calendar == "iso8601" else "GyyyyMMdd"
            date = choose_candidate(patterns, date_skeleton)
            time = choose_candidate(patterns, "Hms")
            assert date is not None and time is not None, (calendar, locale)
            requests.append(({"skeleton": date_skeleton + "HmsSSS"}, ["--combine", *formats, *date, *time]))
            for request, options in requests:
                midnight = ["--midnight-label", patterns["@midnight"]] if "@midnight" in patterns else []
                output = oracle_output(args, locale, calendar, timestamps,
                    ["--decimal", patterns["@decimal"], *midnight, *options], request.get("skeleton", "y"))
                pattern, samples = read_samples(timestamps, output)
                cases.append({"locale": locale, "arguments": {"calendar": calendar, **request}, "icu_pattern": pattern, "samples": samples})
            if calendar == "iso8601":
                categories = json.loads(subprocess.check_output(["node", "--input-type=module", "--eval", "const rules=new Intl.PluralRules(process.argv[1]);console.log(JSON.stringify(Array.from({length:54},(_,value)=>rules.select(value))))", locale], text=True))
                for skeleton, field in [("yw", "w"), ("MMMMW", "W")]:
                    weeks = oracle_output(args, locale, calendar, timestamps, ["--pattern", field])
                    selected = [patterns.get(skeleton + "-count-" + categories[int(line.split("\t")[1])],
                        patterns[skeleton + "-count-other"]) for line in weeks]
                    outcomes = {}
                    for pattern in set(selected):
                        output = oracle_output(args, locale, calendar, timestamps, ["--pattern", pattern])
                        outcomes[pattern] = read_samples(timestamps, output)[1]
                    samples = [dict(outcomes[pattern][index], icu_pattern=pattern)
                        for index, pattern in enumerate(selected)]
                    cases.append({"locale": locale, "arguments": {"calendar": calendar, "skeleton": skeleton}, "samples": samples})
                selected = choose_candidate(patterns, "yMMM")
                output = oracle_output(args, locale, "gregory", timestamps, selected, "yMMM")
                pattern, samples = read_samples(timestamps, output)
                cases.append({"locale": locale, "arguments": {"calendar": "gregory", "skeleton": "yMMM"}, "icu_pattern": pattern, "samples": samples})
    Path(args.output).write_text(json.dumps({"oracle": "ICU 78.3; pinned calendar patterns/decimal symbols; optional CLDR midnight labels; proleptic solar calendars in UTC", "midnight_policy": "ICU field spans receive the pinned optional midnight label at displayed midnight; differing unmodified ICU output is retained as icu_expected.", **({"iso_symbols_policy": "Gregorian display symbols with ICU ISO calendar arithmetic; differing unmodified ICU ISO-symbol output is retained as icu_expected."} if "iso8601" in args.calendars else {}), "cases": cases}, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(cases)} plans / {sum(len(case['samples']) for case in cases)} outcomes")


if __name__ == "__main__":
    main()
