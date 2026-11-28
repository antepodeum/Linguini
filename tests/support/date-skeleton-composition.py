"""Maintainer corpus for ICU composition using pinned date, time, and joining patterns."""

import argparse
import json
import subprocess
from pathlib import Path
from date_skeleton_common import LOCALES, choose_candidate

REQUESTS = [("yMd", "Hm"), ("yyyyMMdd", "HHmm"), ("yMMMd", "Hms"), ("yMMMMd", "hm"), ("yMMMMEEEEd", "hm"), ("yMMMMMd", "hm"), ("GyMMMd", "Hm"), ("MMMd", "Hm"), ("yMd", "Bhm"), ("yMd", "Hmv"), ("yMMMMd", "Hmv")]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exporter", default="target/date-skeleton-inputs")
    parser.add_argument("--oracle", default="target/date-skeleton-oracle")
    parser.add_argument("--output", default="tests/fixtures/codegen/date-skeleton-composition.json")
    args = parser.parse_args()
    records = {}
    for line in subprocess.check_output([args.exporter, *LOCALES], text=True).splitlines():
        locale, skeleton, pattern = line.split("\t")
        records.setdefault(locale, {})[skeleton] = pattern
    timestamps = json.loads(Path("tests/fixtures/codegen/date-year-widths.json").read_text())["cases"][0]["samples"]
    cases = []
    for locale, patterns in records.items():
        formats = [patterns["@dateTimeFormat-" + width] for width in ["full", "long", "medium", "short"]]
        for date, time in REQUESTS:
            date_match = choose_candidate(patterns, date)
            time_match = choose_candidate(patterns, time)
            if date_match is None or time_match is None:
                continue
            requested = date + time
            assert choose_candidate(patterns, requested) is None, "corpus must exercise composition"
            # An exact hm record may deliberately use B (for example zh-TW).
            # ICU otherwise normalizes implicit a and overwrites that pinned choice.
            oracle_time = time
            oracle_time_match = time_match
            if time == "hm" and "B" in time_match[1]:
                oracle_time = "B" + time
                oracle_time_match = ("B" + time_match[0], time_match[1])
            oracle_request = date + oracle_time
            oracle_input = "".join(f"{locale}\t{oracle_request}\t{sample['input']}\n" for sample in timestamps)
            output = subprocess.check_output([args.oracle, "--combine", *formats, *date_match, *oracle_time_match], input=oracle_input, text=True)
            samples = []
            selected = None
            for sample, line in zip(timestamps, output.splitlines(), strict=True):
                selected, expected = line.split("\t")
                samples.append({"input": sample["input"], "iso": sample["iso"], "expected": expected})
            cases.append({"locale": locale, "skeleton": requested, "date_skeleton": date_match[0], "date_pattern": date_match[1], "time_skeleton": time_match[0], "time_pattern": time_match[1], "date_time_formats": formats, "icu_pattern": selected, "oracle_skeleton": oracle_request, "pattern_only": "B" in time_match[1] or "v" in time, "samples": samples})
    Path(args.output).write_text(json.dumps({"oracle": "ICU 78.3; pinned date/time/composition patterns; proleptic Gregorian UTC", "pattern_only_reason": "B retains optional CLDR midnight labels; v uses UTC standard-name type fallback. ICU makes different formatting choices; all cases still check composed patterns.", "cases": cases}, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(cases)} plans / {sum(len(case['samples']) for case in cases)} outcomes")


if __name__ == "__main__":
    main()
