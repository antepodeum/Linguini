"""Maintainer corpus: pinned same-field inputs plus the independent ICU oracle."""

import argparse
import json
import subprocess
from pathlib import Path

LOCALES = ["en", "ru", "fr", "de", "ga", "gd", "ar-EG", "fa", "ja", "zh", "hi", "fi", "ff-Adlm", "ccp", "es", "zh-TW"]
REQUESTS = ["yyyyMMdd", "yMMMMd", "yMMMMdd", "yMMMMMd", "yMMMMMEd", "yMMMMEEEEd", "MMMMd", "MMMMMd", "yQQQQQ", "yQQQQ", "HHmm", "hhmm", "yMMMM", "yMMMMM", "yyyyMMddEEE", "yyyyMMMMddEEEE"]


def fields(skeleton):
    result = {}
    for symbol in skeleton:
        if not symbol.isascii() or not symbol.isalpha():
            return None
        result[symbol] = result.get(symbol, 0) + 1
    return result


def width_class(symbol, width):
    if symbol in "yYS" or symbol in "dHhKkmsMLQq" and width <= 2:
        return "numeric"
    if symbol in "MLQqGabB" and width <= 5 or symbol == "E" and width <= 6 or symbol in "ec" and 3 <= width <= 6:
        return "text"
    return width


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
            target = fields(requested)
            candidates = []
            for base, pattern in patterns.items():
                source = fields(base)
                if source is None or source.keys() != target.keys():
                    continue
                if any(width_class(key, source[key]) != width_class(key, target[key]) for key in source):
                    continue
                candidates.append((sum(abs(source[key] - target[key]) for key in source), base, pattern))
            if not candidates:
                continue
            distance = min(row[0] for row in candidates)
            candidates = [row for row in candidates if row[0] == distance]
            # Conflicting equal-distance choices are deliberately outside this bounded matcher.
            if len(candidates) != 1:
                continue
            _, base, pattern = candidates[0]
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
