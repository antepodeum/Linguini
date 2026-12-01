"""Pinned input selection shared by maintainer skeleton-oracle corpus generators."""

LOCALES = ["en", "ru", "fr", "de", "ga", "gd", "ar-EG", "fa", "ja", "zh", "hi", "fi", "ff-Adlm", "ccp", "es", "zh-TW"]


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


def choose_candidate(patterns, requested):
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
        return None
    distance = min(row[0] for row in candidates)
    candidates = [row for row in candidates if row[0] == distance]
    # Conflicting equal-distance choices are deliberately outside the bounded matcher.
    return candidates[0][1:] if len(candidates) == 1 else None


def read_samples(timestamps, output):
    samples = []
    pattern = None
    for sample, line in zip(timestamps, output, strict=True):
        pattern, expected, *raw = line.split("\t")
        result = {**sample, "expected": expected}
        if raw and raw[0] != expected:
            result["icu_expected"] = raw[0]
        samples.append(result)
    return pattern, samples
