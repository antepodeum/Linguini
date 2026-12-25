// Maintainer oracle: compile with pkg-config --cflags --libs icu-i18n icu-uc.
// Input: locale<TAB>requested skeleton<TAB>UTC epoch milliseconds.
// Output: ICU's best pattern<TAB>formatted proleptic solar-calendar date.
// Optional arguments: pinned base skeleton, pinned pattern. Seed ICU's generator
// with that pair to test width adjustment independently of its bundled CLDR version.
// --combine full long medium short dateSkeleton datePattern timeSkeleton timePattern
// seeds both components and all four pinned composition widths.
// Optional --decimal SEPARATOR and --calendar ID prefixes select pinned input details.
// --midnight-label LABEL enables CLDR's optional midnight policy and appends raw ICU output.
#include <unicode/dtptngen.h>
#include <unicode/dtfmtsym.h>
#include <unicode/fieldpos.h>
#include <unicode/fpositer.h>
#include <unicode/gregocal.h>
#include <unicode/locid.h>
#include <unicode/smpdtfmt.h>
#include <unicode/timezone.h>
#include <unicode/unistr.h>
#include <iostream>
#include <algorithm>
#include <memory>
#include <string>
#include <vector>

int main(int argc, char** argv) {
    bool pinnedDecimal = false;
    icu::UnicodeString decimal;
    icu::UnicodeString midnightLabel;
    bool allowMidnight = false;
    std::string calendarName = "gregorian";
    bool japaneseYear = false;
    std::string timeZone = "Etc/UTC";
    while (argc >= 3) {
        const std::string option(argv[1]);
        if (option == "--decimal") {
            pinnedDecimal = true;
            decimal = icu::UnicodeString::fromUTF8(argv[2]);
        } else if (option == "--time-zone") {
            timeZone = argv[2];
            // ICU custom zone IDs require the GMT prefix for signed offsets.
            if (timeZone.find_first_of("+-") == 0) timeZone.insert(0, "GMT");
        } else if (option == "--calendar") {
            calendarName = argv[2];
            if (calendarName == "gregory") calendarName = "gregorian";
        } else if (option == "--japanese-year") {
            japaneseYear = std::string(argv[2]) == "true";
        } else if (option == "--midnight-label") {
            allowMidnight = true;
            midnightLabel = icu::UnicodeString::fromUTF8(argv[2]);
        } else break;
        argc -= 2;
        argv += 2;
    }
    const bool directPattern = argc == 3 && std::string(argv[1]) == "--pattern";
    const bool combine = argc == 10 && std::string(argv[1]) == "--combine";
    if (argc != 1 && argc != 3 && !combine) return 2;
    std::unique_ptr<icu::TimeZone> zone(
        icu::TimeZone::createTimeZone(icu::UnicodeString::fromUTF8(timeZone)));
    if (!zone || *zone == icu::TimeZone::getUnknown()) {
        std::cerr << "Unknown time zone " << timeZone << '\n';
        return 2;
    }
    std::string line;
    while (std::getline(std::cin, line)) {
        const auto first = line.find('\t');
        const auto second = first == std::string::npos ? first : line.find('\t', first + 1);
        if (first == std::string::npos || second == std::string::npos) return 2;
        UErrorCode status = U_ZERO_ERROR;
        auto locale = icu::Locale::forLanguageTag(line.substr(0, first), status);
        locale.setKeywordValue("calendar", calendarName.c_str(), status);
        std::unique_ptr<icu::DateTimePatternGenerator> generator(
            argc == 3 || combine ? icu::DateTimePatternGenerator::createEmptyInstance(status)
                : icu::DateTimePatternGenerator::createInstance(locale, status));
        if (!generator || U_FAILURE(status)) return 3;
        if (pinnedDecimal) generator->setDecimal(decimal);
        if (argc == 3 && !directPattern) {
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
        const auto pattern = directPattern ? icu::UnicodeString::fromUTF8(argv[2]) : generator->getBestPattern(skeleton, status);
        // ISO changes week arithmetic; use Gregorian display symbols, which ICU's
        // ISO symbol table omits (for example, English month names are empty).
        auto symbolsLocale = locale;
        if (calendarName == "iso8601") symbolsLocale.setKeywordValue("calendar", "gregorian", status);
        icu::SimpleDateFormat formatter(pattern, symbolsLocale, status);
        auto* calendar = icu::Calendar::createInstance(*zone, locale, status);
        auto* gregorian = dynamic_cast<icu::GregorianCalendar*>(calendar);
        if (!calendar || std::string(calendar->getType()) != calendarName ||
            (!gregorian && calendarName != "indian")) {
            delete calendar;
            return 4;
        }
        if (gregorian) gregorian->setGregorianChange(-8640000000000000.0, status);
        formatter.adoptCalendar(calendar);
        if (calendarName == "iso8601") formatter.adoptDateFormatSymbols(new icu::DateFormatSymbols(symbolsLocale, status));
        if (japaneseYear) {
            auto numbering = locale;
            numbering.setKeywordValue("numbers", "jpanyear", status);
            formatter.adoptNumberFormat(icu::UnicodeString("y"), icu::NumberFormat::createInstance(numbering, status), status);
        }
        if (U_FAILURE(status)) {
            std::cerr << u_errorName(status) << '\n';
            return 3;
        }
        icu::UnicodeString result;
        calendar->setTime(std::stod(line.substr(second + 1)), status);
        icu::FieldPositionIterator positions;
        formatter.format(*calendar, result, &positions, status);
        icu::UnicodeString original(result);
        if (calendarName == "iso8601") {
            icu::SimpleDateFormat rawFormatter(pattern, locale, status);
            rawFormatter.setCalendar(*calendar);
            original.remove();
            rawFormatter.format(*calendar, original, nullptr, status);
        }
        if (allowMidnight && !midnightLabel.isEmpty()) {
            const auto displayed = icu::DateTimePatternGenerator::staticGetSkeleton(pattern, status);
            const bool midnight = calendar->get(UCAL_HOUR_OF_DAY, status) == 0 &&
                (displayed.indexOf(u'm') < 0 || calendar->get(UCAL_MINUTE, status) == 0) &&
                (displayed.indexOf(u's') < 0 || calendar->get(UCAL_SECOND, status) == 0) &&
                (displayed.indexOf(u'S') < 0 || calendar->get(UCAL_MILLISECOND, status) == 0);
            if (midnight) {
                std::vector<std::pair<int32_t, int32_t>> ranges;
                icu::FieldPosition position;
                while (positions.next(position)) {
                    if (position.getField() == UDAT_FLEXIBLE_DAY_PERIOD_FIELD) {
                        ranges.emplace_back(position.getBeginIndex(), position.getEndIndex());
                    }
                }
                std::sort(ranges.rbegin(), ranges.rend());
                for (const auto& range : ranges) result.replaceBetween(range.first, range.second, midnightLabel);
            }
        }
        if (U_FAILURE(status)) return 3;
        std::string pattern_text, formatted;
        pattern.toUTF8String(pattern_text);
        result.toUTF8String(formatted);
        std::cout << pattern_text << '\t' << formatted;
        if (allowMidnight || calendarName == "iso8601") {
            std::string unmodified;
            original.toUTF8String(unmodified);
            std::cout << '\t' << unmodified;
        }
        std::cout << '\n';
    }
}
