"""Maintainer corpus: ICU adds fractional seconds using pinned patterns and decimal symbols."""

import argparse
import json
import subprocess
from pathlib import Path

from date_skeleton_common import LOCALES, choose_candidate

REQUESTS = [
    ("", "HmsS"), ("", "HmsSS"), ("", "HmsSSS"), ("", "HmsSSSSSS"),
    ("", "msSSS"), ("", "mmssSSSSS"),
    ("yMd", "HmsSSS"), ("yyyyMMdd", "HHmmssSSSSS"),
]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--exporter", default="target/date-skeleton-inputs")
    parser.add_argument("--oracle", default="target/date-skeleton-oracle")
    parser.add_argument("--output", default="tests/fixtures/codegen/date-skeleton-fractions.json")
    args = parser.parse_args()
    records = {}
    for line in subprocess.check_output([args.exporter, *LOCALES], text=True).splitlines():
        locale, skeleton, pattern = line.split("\t")
        records.setdefault(locale, {})[skeleton] = pattern
    timestamps = json.loads(Path("tests/fixtures/codegen/date-year-widths.json").read_text())["cases"][0]["samples"]
    for value, iso in [
        (-1, "1969-12-31T23:59:59.999Z"), (1, "1970-01-01T00:00:00.001Z"),
        (12, "1970-01-01T00:00:00.012Z"), (123, "1970-01-01T00:00:00.123Z"),
        (999, "1970-01-01T00:00:00.999Z"), (1704067200123, "2024-01-01T00:00:00.123Z"),
    ]:
        timestamps.append({"input": value, "iso": iso})
    cases = []
    for locale, patterns in records.items():
        for date, time in REQUESTS:
            requested = date + time
            time_match = choose_candidate(patterns, time.replace("S", ""))
            assert time_match is not None, (locale, requested)
            command = [args.oracle, "--decimal", patterns["@decimal"]]
            metadata = {"time_skeleton": time_match[0], "time_pattern": time_match[1]}
            if date:
                date_match = choose_candidate(patterns, date)
                assert date_match is not None, (locale, requested)
                formats = [patterns["@dateTimeFormat-" + width] for width in ["full", "long", "medium", "short"]]
                command.extend(["--combine", *formats, *date_match, *time_match])
                metadata.update(date_skeleton=date_match[0], date_pattern=date_match[1], date_time_formats=formats)
            else:
                command.extend(time_match)
            oracle_input = "".join(f"{locale}\t{requested}\t{sample['input']}\n" for sample in timestamps)
            output = subprocess.check_output(command, input=oracle_input, text=True)
            samples = []
            selected = None
            for sample, line in zip(timestamps, output.splitlines(), strict=True):
                selected, expected = line.split("\t")
                samples.append({"input": sample["input"], "iso": sample["iso"], "expected": expected})
            cases.append({"locale": locale, "skeleton": requested, "decimal": patterns["@decimal"], **metadata, "icu_pattern": selected, "samples": samples})
    Path(args.output).write_text(json.dumps({"oracle": "ICU 78.3; pinned seconds/date/join patterns and decimal symbols; proleptic Gregorian UTC", "cases": cases}, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(cases)} plans / {sum(len(case['samples']) for case in cases)} outcomes")


if __name__ == "__main__":
    main()
