"""Independent numeric week fields using ICU's selected calendar and territory rules."""

import argparse
import json
import subprocess
from pathlib import Path

from date_skeleton_common import read_samples


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--oracle", default="target/date-skeleton-oracle")
    parser.add_argument("--output", default="tests/fixtures/codegen/date-week-numbers.json")
    args = parser.parse_args()
    timestamps = json.loads(subprocess.check_output([
        "node", "--input-type=module", "--eval", """
const values=[-8640000000000000,8640000000000000,-62167219200000,
 Date.UTC(2020,11,31,23,45),Date.UTC(2021,0,1),Date.UTC(2021,0,3),Date.UTC(2021,0,4),
 Date.UTC(2021,4,30),Date.UTC(2024,1,29),Date.UTC(2024,11,31,23,45)];
console.log(JSON.stringify(values.map(input=>({input,iso:new Date(input).toISOString()}))));
"""], text=True))
    cases = []
    for locale in ["en", "en-GB", "ar-EG", "ff-Adlm", "ccp"]:
        for calendar in ["gregory", "iso8601", "buddhist", "roc", "japanese"]:
            for offset in ["UTC", "+05:30", "-08:00"]:
                for skeleton in ["w", "ww", "W"]:
                    text = "".join(f"{locale}\t{skeleton}\t{sample['input']}\n" for sample in timestamps)
                    command = [args.oracle, "--calendar", calendar, "--time-zone",
                               "Etc/UTC" if offset == "UTC" else "GMT" + offset]
                    lines = subprocess.check_output(command, input=text, text=True).splitlines()
                    pattern, samples = read_samples(timestamps, lines)
                    cases.append({"locale": locale, "arguments": {"calendar": calendar,
                                  "time_zone": offset, "skeleton": skeleton},
                                  "icu_pattern": pattern, "samples": samples})
    Path(args.output).write_text(json.dumps({
        "oracle": "ICU 78.3; numeric week fields; five calendar policies, territory rules and fixed offsets",
        "cases": cases,
    }, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(cases)} plans / {sum(len(case['samples']) for case in cases)} outcomes")


if __name__ == "__main__":
    main()
