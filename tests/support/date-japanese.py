"""ICU oracle for pinned Japanese era boundaries and calendar-specific first-year rules."""

import argparse
import json
import subprocess
from pathlib import Path

from date_skeleton_common import choose_candidate


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exporter", default="target/date-skeleton-inputs")
    parser.add_argument("--oracle", default="target/date-skeleton-oracle")
    parser.add_argument("--output", default="tests/fixtures/codegen/date-japanese.json")
    args = parser.parse_args()
    eras = [list(map(int, line.split("\t"))) for line in subprocess.check_output(
        [args.exporter, "--japanese-eras"], text=True).splitlines()]
    samples = json.loads(subprocess.check_output(["node", "--input-type=module", "--eval", """
const eras=JSON.parse(process.argv[1]);
const samples=eras.flatMap(([,year,month,day])=>{
 const date=new Date(0);date.setUTCFullYear(year,month-1,day);
 return [-1,0,1].map(delta=>new Date(date.getTime()+delta*86400000));
});
for(const year of [-271820,0,644,645,2019,2024,9999,275000]) {
 const date=new Date(0);date.setUTCFullYear(year,0,1);samples.push(date);
}
console.log(JSON.stringify(samples.map(date=>({input:date.getTime(),iso:date.toISOString()}))));
""", json.dumps(eras)], text=True))
    records = {}
    locales = ["en", "ja", "ru", "fr", "gd", "zh", "ar-EG", "hi", "th", "zh-Hant", "ff-Adlm"]
    for line in subprocess.check_output([args.exporter, "--calendar", "japanese", *locales], text=True).splitlines():
        locale, skeleton, pattern = line.split("\t")
        records.setdefault(locale, {})[skeleton] = pattern
    cases = []
    for locale, patterns in records.items():
        requests = []
        for style in ["full", "long", "medium", "short"]:
            pattern = patterns["@dateFormat-" + style]
            year_rule = pattern in [value for name, value in patterns.items() if name.startswith("@japaneseYear-")]
            requests.append(({"style": style}, ["--japanese-year", str(year_rule).lower(), "--pattern", pattern]))
        for skeleton in ["Gy", "Gyy", "GyyyyMMdd", "yMMMd", "Hm"]:
            selected = choose_candidate(patterns, skeleton)
            assert selected is not None, (locale, skeleton)
            requests.append(({"skeleton": skeleton}, list(selected)))
        for request, options in requests:
            # Every boundary is independently checked in two locales. Remaining
            # requests cover modern eras, pre-first-era/negative years, and extremes.
            selected = samples if locale in ["en", "ja"] and request == {"skeleton": "GyyyyMMdd"} else samples[-23:]
            text = "".join(f"{locale}\t{request.get('skeleton', 'y')}\t{sample['input']}\n" for sample in selected)
            output = subprocess.check_output([args.oracle, "--calendar", "japanese", "--decimal", patterns["@decimal"], *options], input=text, text=True)
            results = []
            for sample, line in zip(selected, output.splitlines(), strict=True):
                pattern, expected = line.split("\t")[:2]
                results.append({**sample, "expected": expected})
            cases.append({"locale": locale, "arguments": {"calendar": "japanese", **request}, "icu_pattern": pattern, "samples": results})
    Path(args.output).write_text(json.dumps({"oracle": "ICU 78.3; pinned Japanese calendar patterns, era starts, per-style jpanyear override; proleptic Gregorian UTC", "cases": cases}, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(cases)} plans / {sum(len(case['samples']) for case in cases)} outcomes")


if __name__ == "__main__":
    main()
