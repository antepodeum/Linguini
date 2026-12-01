"""Independent numeric week fields using ICU's selected calendar and territory rules."""

import argparse
import json
import subprocess
from pathlib import Path

from date_skeleton_common import read_samples


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--oracle", default="target/date-skeleton-oracle")
    parser.add_argument("--wording", action="store_true")
    parser.add_argument("--output")
    args = parser.parse_args()
    output = args.output or ("tests/fixtures/codegen/date-week-appends.json" if args.wording else "tests/fixtures/codegen/date-week-numbers.json")
    timestamps = json.loads(subprocess.check_output([
        "node", "--input-type=module", "--eval", """
const values=[-8640000000000000,8640000000000000,-62167219200000,
 Date.UTC(2020,11,31,23,45),Date.UTC(2021,0,1),Date.UTC(2021,0,3),Date.UTC(2021,0,4),
 Date.UTC(2021,4,30),Date.UTC(2024,1,29),Date.UTC(2024,11,31,23,45)];
if(process.argv[1]==='wording') {
 for(const [year,month,day] of [[-544,0,1],[-543,0,1],[-542,0,1],[644,11,31],[645,0,1],
  [1911,11,31],[1912,0,1],[1989,0,7],[1989,0,8],[2019,3,30],[2019,4,1]]) {
  values.push(Date.UTC(year,month,day));
 }
}
console.log(JSON.stringify(values.map(input=>({input,iso:new Date(input).toISOString()}))));
""", "wording" if args.wording else "numeric"], text=True))
    cases = []
    locales = ["en", "en-GB", "fr", "ru", "ja", "ar-EG", "ff-Adlm", "ccp"] if args.wording else ["en", "en-GB", "ar-EG", "ff-Adlm", "ccp"]
    calendars = ["buddhist", "roc", "japanese"] if args.wording else ["gregory", "iso8601", "buddhist", "roc", "japanese"]
    for locale in locales:
        for calendar in calendars:
            for offset in ["UTC", "+05:30", "-08:00"]:
                for skeleton in (["yw", "MMMMW"] if args.wording else ["w", "ww", "W"]):
                    text = "".join(f"{locale}\t{skeleton}\t{sample['input']}\n" for sample in timestamps)
                    command = [args.oracle, "--calendar", calendar, "--time-zone",
                               "Etc/UTC" if offset == "UTC" else "GMT" + offset]
                    lines = subprocess.check_output(command, input=text, text=True).splitlines()
                    pattern, samples = read_samples(timestamps, lines)
                    cases.append({"locale": locale, "arguments": {"calendar": calendar,
                                  "time_zone": offset, "skeleton": skeleton},
                                  "icu_pattern": pattern, "samples": samples})
    Path(output).write_text(json.dumps({
        "oracle": ("ICU 78.3; non-Gregorian week append patterns and localized labels; calendar/era boundaries and fixed offsets" if args.wording else "ICU 78.3; numeric week fields; five calendar policies, territory rules and fixed offsets"),
        "cases": cases,
    }, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(cases)} plans / {sum(len(case['samples']) for case in cases)} outcomes")


if __name__ == "__main__":
    main()
