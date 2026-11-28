// Maintainer oracle: compile with pkg-config --cflags --libs icu-i18n icu-uc.
// Input: locale<TAB>requested skeleton<TAB>UTC epoch milliseconds.
// Output: ICU's best pattern<TAB>formatted proleptic Gregorian date.
// Optional arguments: pinned base skeleton, pinned pattern. Seed ICU's generator
// with that pair to test width adjustment independently of its bundled CLDR version.
// --combine full long medium short dateSkeleton datePattern timeSkeleton timePattern
// seeds both components and all four pinned composition widths.
// An optional --decimal SEPARATOR prefix seeds the pinned fractional-second separator.
#include <unicode/dtptngen.h>
#include <unicode/gregocal.h>
#include <unicode/locid.h>
#include <unicode/smpdtfmt.h>
#include <unicode/timezone.h>
#include <unicode/unistr.h>
#include <iostream>
#include <memory>
#include <string>

int main(int argc, char** argv) {
    const bool pinnedDecimal = argc >= 3 && std::string(argv[1]) == "--decimal";
    const auto decimal = pinnedDecimal ? icu::UnicodeString::fromUTF8(argv[2]) : icu::UnicodeString();
    if (pinnedDecimal) {
        argc -= 2;
        argv += 2;
    }
    const bool combine = argc == 10 && std::string(argv[1]) == "--combine";
    if (argc != 1 && argc != 3 && !combine) return 2;
    std::string line;
    while (std::getline(std::cin, line)) {
        const auto first = line.find('\t');
        const auto second = first == std::string::npos ? first : line.find('\t', first + 1);
        if (first == std::string::npos || second == std::string::npos) return 2;
        UErrorCode status = U_ZERO_ERROR;
        auto locale = icu::Locale::forLanguageTag(line.substr(0, first), status);
        locale.setKeywordValue("calendar", "gregorian", status);
        std::unique_ptr<icu::DateTimePatternGenerator> generator(
            argc == 3 || combine ? icu::DateTimePatternGenerator::createEmptyInstance(status)
                : icu::DateTimePatternGenerator::createInstance(locale, status));
        if (!generator || U_FAILURE(status)) return 3;
        if (pinnedDecimal) generator->setDecimal(decimal);
        if (argc == 3) {
            icu::UnicodeString conflict;
            generator->addPatternWithSkeleton(icu::UnicodeString::fromUTF8(argv[2]),
                icu::UnicodeString::fromUTF8(argv[1]), true, conflict, status);
        }
        if (combine) {
            for (int width = 0; width < 4; width++) {
                generator->setDateTimeFormat(static_cast<UDateFormatStyle>(width),
                    icu::UnicodeString::fromUTF8(argv[2 + width]), status);
            }
            for (int index = 6; index < 10; index += 2) {
                icu::UnicodeString conflict;
                generator->addPatternWithSkeleton(icu::UnicodeString::fromUTF8(argv[index + 1]),
                    icu::UnicodeString::fromUTF8(argv[index]), true, conflict, status);
            }
        }
        const auto skeleton = icu::UnicodeString::fromUTF8(line.substr(first + 1, second - first - 1));
        const auto pattern = generator->getBestPattern(skeleton, status);
        icu::SimpleDateFormat formatter(pattern, locale, status);
        auto* calendar = new icu::GregorianCalendar(
            icu::TimeZone::createTimeZone(icu::UnicodeString("Etc/UTC")), locale, status);
        calendar->setGregorianChange(-8640000000000000.0, status);
        formatter.adoptCalendar(calendar);
        if (U_FAILURE(status)) {
            std::cerr << u_errorName(status) << '\n';
            return 3;
        }
        icu::UnicodeString result;
        formatter.format(std::stod(line.substr(second + 1)), result);
        std::string pattern_text, formatted;
        pattern.toUTF8String(pattern_text);
        result.toUTF8String(formatted);
        std::cout << pattern_text << '\t' << formatted << '\n';
    }
}
