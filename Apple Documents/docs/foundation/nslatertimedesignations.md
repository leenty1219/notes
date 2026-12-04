---
title: "NSLaterTimeDesignations"
path: /documentation/foundation/nslatertimedesignations
url: https://developer.apple.com/documentation/foundation/nslatertimedesignations
kind: var
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.5)"
---

# NSLaterTimeDesignations

*Global Variable*

Key for an array of strings that denote a time in the future.

**Availability:** macOS 10.0+ (deprecated 10.5)

```occ
extern NSString * const NSLaterTimeDesignations;
```

## Discussion

Strings in this array are adjectives that modify a value from `NSYearMonthWeekDesignations`.

The default is an array that contains a single string, “next”.

## See Also

### Date & Time Information

- [`NSAMPMDesignation`](nsampmdesignation.md) — Key for the value that specifies how the morning and afternoon designations are printed, affecting strings that use the `%p` format specifier. *(deprecated)*
- [`NSDateFormatString`](nsdateformatstring.md) — Key for the format string that specifies how dates are printed using the date format specifiers. *(deprecated)*
- [`NSDateTimeOrdering`](nsdatetimeordering.md) — Key for the string that specifies how to use ambiguous numbers in date strings. *(deprecated)*
- [`NSEarlierTimeDesignations`](nsearliertimedesignations.md) — Key for an array of strings that denote a time in the past. *(deprecated)*
- [`NSHourNameDesignations`](nshournamedesignations.md) — Key for strings that identify the time of day. *(deprecated)*
- [`NSMonthNameArray`](nsmonthnamearray.md) — Key for the value that specifies the names for the months, affecting strings that use the `%B` format specifier. *(deprecated)*
- [`NSNextDayDesignations`](nsnextdaydesignations.md) — Key for an array of strings that denote the day after today. *(deprecated)*
- [`NSNextNextDayDesignations`](nsnextnextdaydesignations.md) — Key for an array of strings that denote the day after tomorrow. *(deprecated)*
- [`NSPriorDayDesignations`](nspriordaydesignations.md) — Key for an array of strings that denote the day before today. *(deprecated)*
- [`NSShortDateFormatString`](nsshortdateformatstring.md) — Key for a format string that specifies how dates are abbreviated. *(deprecated)*
- [`NSShortWeekDayNameArray`](nsshortweekdaynamearray.md) — Key for an array of strings that specify the abbreviations for the days of the week, affecting strings that use the %a format specifier. *(deprecated)*
- [`NSShortMonthNameArray`](nsshortmonthnamearray.md) — Key for an array of strings that specify the abbreviations for the months, affecting strings that use the `%b` format specifier. *(deprecated)*
- [`NSShortTimeDateFormatString`](nsshorttimedateformatstring.md) — Key for a format string that specifies how times and dates are abbreviated. *(deprecated)*
- [`NSThisDayDesignations`](nsthisdaydesignations.md) — Key for an array of strings that specify what this day is called. *(deprecated)*
- [`NSTimeDateFormatString`](nstimedateformatstring.md) — Key for the value that specifies how dates with times are printed, affecting strings that use the format specifiers `%c`, `%X`, or `%x`. *(deprecated)*
