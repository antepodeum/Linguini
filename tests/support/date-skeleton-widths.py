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
            # Preserve explicit flexible periods in pinned implicit-hour records.
            # Otherwise ICU rewrites B to a while adjusting the requested widths.
            oracle_requested, oracle_base = requested, base
            if "B" in pattern and "B" not in requested:
                oracle_requested, oracle_base = "B" + requested, "B" + base
            midnight = ["--midnight-label", patterns["@midnight"]] if "B" in pattern and "@midnight" in patterns else []
            oracle_input = "".join(f"{locale}\t{oracle_requested}\t{sample['input']}\n" for sample in timestamps)
            output = subprocess.check_output([args.oracle, *midnight, oracle_base, pattern], input=oracle_input, text=True)
            samples = []
            selected = None
            for sample, line in zip(timestamps, output.splitlines(), strict=True):
                parts = line.split("\t")
                selected, expected = parts[:2]
                result = {"input": sample["input"], "iso": sample["iso"], "expected": expected}
                if midnight and parts[2] != expected:
                    result["icu_expected"] = parts[2]
                samples.append(result)
            case = {"locale": locale, "skeleton": requested, "base_skeleton": base, "base_pattern": pattern, "icu_pattern": selected, "samples": samples}
            if oracle_requested != requested:
                case["oracle_skeleton"] = oracle_requested
            cases.append(case)
    Path(args.output).write_text(json.dumps({"oracle": "ICU 78.3; pinned same-field skeleton/pattern pairs and flexible-period overrides; optional CLDR midnight labels; proleptic Gregorian UTC", "midnight_policy": "ICU field spans receive the pinned optional midnight label at displayed midnight; differing unmodified ICU output is retained as icu_expected.", "cases": cases}, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(cases)} plans / {sum(len(case['samples']) for case in cases)} outcomes")


if __name__ == "__main__":
    main()
