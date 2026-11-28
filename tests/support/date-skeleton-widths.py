"""Maintainer corpus: pinned same-field inputs plus the independent ICU oracle."""

import argparse
import json
import subprocess
from pathlib import Path

from date_skeleton_common import LOCALES, choose_candidate

REQUESTS = ["yyyyMMdd", "yMMMMd", "yMMMMdd", "yMMMMMd", "yMMMMMEd", "yMMMMEEEEd", "MMMMd", "MMMMMd", "yQQQQQ", "yQQQQ", "HHmm", "hhmm", "yMMMM", "yMMMMM", "yyyyMMddEEE", "yyyyMMMMddEEEE"]

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exporter", default="target/date-skeleton-inputs")
    parser.add_argument("--oracle", default="target/date-skeleton-oracle")
    parser.add_argument("--output", default="tests/fixtures/codegen/date-skeleton-widths.json")
    args = parser.parse_args()
    records = {}
    for line in subprocess.check_output([args.exporter, *LOCALES], text=True).splitlines():
        locale, skeleton, pattern = line.split("\t")
        records.setdefault(locale, {})[skeleton] = pattern
    timestamps = json.loads(Path("tests/fixtures/codegen/date-year-widths.json").read_text())["cases"][0]["samples"]
    cases = []
    for locale, patterns in records.items():
        for requested in REQUESTS:
            selected_input = choose_candidate(patterns, requested)
            if selected_input is None:
                continue
            base, pattern = selected_input
            oracle_input = "".join(f"{locale}\t{requested}\t{sample['input']}\n" for sample in timestamps)
            output = subprocess.check_output([args.oracle, base, pattern], input=oracle_input, text=True)
            samples = []
            selected = None
            for sample, line in zip(timestamps, output.splitlines(), strict=True):
                selected, expected = line.split("\t")
                samples.append({"input": sample["input"], "iso": sample["iso"], "expected": expected})
            cases.append({"locale": locale, "skeleton": requested, "base_skeleton": base, "base_pattern": pattern, "icu_pattern": selected, "samples": samples})
    Path(args.output).write_text(json.dumps({"oracle": "ICU 78.3; pinned same-field skeleton/pattern pairs; proleptic Gregorian UTC", "cases": cases}, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(cases)} plans / {sum(len(case['samples']) for case in cases)} outcomes")


if __name__ == "__main__":
    main()
