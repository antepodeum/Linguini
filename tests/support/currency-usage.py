"""Independent ICU reference results for pinned standard/cash currency patterns."""

import argparse
import json
import subprocess
import unicodedata
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", default="crates/linguini-cldr-macros/vendor/cldr-json/cldr-json")
    parser.add_argument("--oracle", default="target/number-style-oracle")
    parser.add_argument("--output", default="tests/fixtures/codegen/currency-usage.json")
    parser.add_argument(
        "--display", nargs="+", choices=["symbol", "code", "narrowSymbol"],
        default=["symbol", "code"],
    )
    args = parser.parse_args()
    root = Path(args.source) / "cldr-numbers-full/main"
    fractions = json.loads((Path(args.source) / "cldr-core/supplemental/currencyData.json").read_text())["supplemental"]["currencyData"]["fractions"]
    selections = [("en", code) for code in ["CHF", "CAD", "DKK", "HUF", "CZK", "USD", "JPY", "BHD", "ZZZ"]]
    selections += [("de-CH", "CHF"), ("da", "DKK"), ("fr-CH", "CHF"), ("fr", "CAD"), ("ar-EG", "CHF"), ("hi", "HUF"), ("ff-Adlm", "DKK")]
    values = ["0", "-0", "0.024", "0.025", "0.075", "-0.025", "0.25", "-0.25", "2.5", "-2.5", "1.005", "1234.567", "999.975", "99999999999999999999.975"]
    cases = []
    for locale, code in selections:
        numbers = json.loads((root / locale / "numbers.json").read_text())["main"][locale]["numbers"]
        system = numbers["defaultNumberingSystem"]
        patterns = numbers["currencyFormats-numberSystem-" + system]
        symbols = json.loads((root / locale / "currencies.json").read_text())["main"][locale]["numbers"]["currencies"]
        for accounting in [False, True]:
            key = "accounting" if accounting and "accounting" in patterns else "standard"
            for display in args.display:
                record = symbols.get(code, {})
                standard = record.get("symbol", code)
                if display == "code":
                    symbol = code
                elif display == "narrowSymbol":
                    symbol = record.get("symbol-alt-narrow", standard)
                else:
                    symbol = standard
                pattern = patterns[key]
                positive = pattern.split(";")[0]
                assert positive.count("¤") == 1, pattern
                before = positive.index("¤") < positive.index("0")
                if unicodedata.category(symbol[-1] if before else symbol[0]).startswith("L"):
                    pattern = patterns.get(key + "-alphaNextToNumber", pattern)
                for usage in ["standard", "cash"]:
                    text = "".join(f"{locale}\t{pattern}\t{numbers['minimumGroupingDigits']}\t{value}\n" for value in values)
                    fraction = fractions.get(code, fractions["DEFAULT"])
                    digits = fraction.get("_cashDigits", fraction["_digits"]) if usage == "cash" else fraction["_digits"]
                    output = subprocess.check_output([args.oracle, code, display, usage, digits], input=text, text=True).splitlines()
                    raw = subprocess.check_output([args.oracle, code, display, usage], input=text, text=True).splitlines()
                    samples = []
                    for value, expected, original in zip(values, output, raw, strict=True):
                        sample = {"input": value, "expected": expected}
                        if original != expected:
                            sample["icu_expected"] = original
                        samples.append(sample)
                    cases.append({"locale": locale, "arguments": {"code": code, "accounting": str(accounting).lower(), "display": display, "usage": usage}, "pattern": pattern,
                                  "samples": samples})
    Path(args.output).write_text(json.dumps({"oracle": "ICU 78.3 exact decimals, pinned alpha-next-to-number patterns and fraction widths, standard/cash rounding, half-up ties, legacy spacing disabled, full digit strings", "precision_policy": "Pinned digits/cashDigits set both fraction bounds. Differing raw ICU precision is retained as icu_expected.", "cases": cases}, ensure_ascii=False, indent=2) + "\n")
    print(f"{len(cases)} plans / {sum(len(case['samples']) for case in cases)} outcomes")


if __name__ == "__main__":
    main()
