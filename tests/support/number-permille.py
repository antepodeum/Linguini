"""Independent ICU per-mille results, using the pinned percent layout and per-mille slot."""

import argparse
import json
import subprocess
from pathlib import Path


def per_mille_pattern(pattern):
    result = []
    quoted = False
    index = 0
    replaced = 0
    while index < len(pattern):
        symbol = pattern[index]
        if symbol == "'":
            if index + 1 < len(pattern) and pattern[index + 1] == "'":
                result.append("''")
                index += 2
                continue
            quoted = not quoted
        if symbol == "%" and not quoted:
            symbol = "‰"
            replaced += 1
        result.append(symbol)
        index += 1
    if quoted or not replaced:
        raise ValueError(f"missing unquoted percent slot: {pattern!r}")
    return "".join(result)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", default="crates/linguini-cldr-macros/vendor/cldr-json/cldr-json")
    parser.add_argument("--oracle", default="target/number-style-oracle")
    parser.add_argument("--output", default="tests/fixtures/codegen/permille-styles.json")
    args = parser.parse_args()
    percent = json.loads(Path("tests/fixtures/codegen/percent-styles.json").read_text())
    cases = []
    for source in percent["cases"]:
        locale = source["locale"]
        numbers = json.loads((Path(args.source) / "cldr-numbers-full/main" / locale / "numbers.json").read_text())["main"][locale]["numbers"]
        system = numbers["defaultNumberingSystem"]
        pattern = numbers["percentFormats-numberSystem-" + system]["standard"]
        if pattern != source["pattern"]:
            raise ValueError(f"stale pinned percent pattern for {locale}")
        selected = per_mille_pattern(pattern)
        values = list(dict.fromkeys([sample["input"] for sample in source["samples"]] + [
            "0.00049", "0.0005", "-0.0005", "0.00099", "0.0015", "0.9995", "-0.9995",
        ]))
        grouping = int(numbers.get("minimumGroupingDigits", "1"))
        request = "".join(f"{locale}\t{selected}\t{grouping}\t{value}\n" for value in values)
        result = subprocess.run([args.oracle], input=request, text=True, encoding="utf-8", capture_output=True, check=True)
        expected = result.stdout.splitlines()
        if len(expected) != len(values):
            raise ValueError(f"incomplete per-mille oracle output for {locale}")
        cases.append({"locale": locale, "percent_pattern": pattern, "pattern": selected,
                      "minimum_grouping_digits": grouping,
                      "samples": [{"input": value, "expected": output} for value, output in zip(values, expected)]})
    result = {"oracle": "ICU 78.3; exact decimal inputs; pinned percent layout with unquoted scaling slots changed to per-mille; half-up rounding; full Unicode digits in numeric fields", "cases": cases}
    Path(args.output).write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(cases)} locale plans / {sum(len(case['samples']) for case in cases)} outcomes")


if __name__ == "__main__":
    main()
