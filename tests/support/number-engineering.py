"""Independent ICU reference results for source-selectable engineering notation."""

import argparse
import json
import subprocess
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", default="crates/linguini-cldr-macros/vendor/cldr-json/cldr-json")
    parser.add_argument("--oracle", default="target/number-style-oracle")
    parser.add_argument("--output", default="tests/fixtures/codegen/engineering-styles.json")
    args = parser.parse_args()
    scientific = json.loads(Path("tests/fixtures/codegen/scientific-styles.json").read_text())
    cases = []
    for source in scientific["cases"]:
        locale = source["locale"]
        numbers = json.loads((Path(args.source) / "cldr-numbers-full/main" / locale / "numbers.json").read_text())["main"][locale]["numbers"]
        system = numbers["defaultNumberingSystem"]
        pattern = numbers["scientificFormats-numberSystem-" + system]["standard"]
        if pattern != source["pattern"]:
            raise ValueError(f"stale pinned scientific input for {locale}")
        engineering = {"#E0": "###E0", "[#E0]": "[###E0]", "#": "###E0"}[pattern]
        values = list(dict.fromkeys([sample["input"] for sample in source["samples"]] + [
            "0.0009999995", "0.001", "0.000001", "0.000000001", "999.9999999999",
            "999999.9999", "12345.678", "-12345.678", "1e-9", "1e9",
        ]))
        grouping = int(numbers.get("minimumGroupingDigits", "1"))
        request = "".join(f"{locale}\t{engineering}\t{grouping}\t{value}\n" for value in values)
        result = subprocess.run([args.oracle], input=request, text=True, encoding="utf-8", capture_output=True, check=True)
        expected = result.stdout.splitlines()
        if len(expected) != len(values):
            raise ValueError(f"oracle returned an incomplete result for {locale}")
        cases.append({"locale": locale, "scientific_pattern": pattern, "pattern": engineering,
                      "minimum_grouping_digits": grouping,
                      "samples": [{"input": value, "expected": output} for value, output in zip(values, expected)]})
    result = {"oracle": "ICU 78.3, exact decimal input, pinned scientific affixes/symbols with three-digit engineering exponent groups; minimal exponent added for patterns without one; full Unicode digit strings applied only to ICU numeric fields", "cases": cases}
    Path(args.output).write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(cases)} locale plans; {sum(len(case['samples']) for case in cases)} independent outcomes")


if __name__ == "__main__":
    main()
