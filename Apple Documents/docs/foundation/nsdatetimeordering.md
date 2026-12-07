---
title: "NSDateTimeOrdering"
path: /documentation/foundation/nsdatetimeordering
url: https://developer.apple.com/documentation/foundation/nsdatetimeordering
kind: var
module: Foundation
platforms: "macOS 10.0+ (deprecated 10.5)"
---

# NSDateTimeOrdering

*Global Variable*

Key for the string that specifies how to use ambiguous numbers in date strings.

**Availability:** macOS 10.0+ (deprecated 10.5)

```occ
extern NSString * const NSDateTimeOrdering;
```

## Discussion

Specify this value as a permutation of the letters M (month), D (day), Y (year), and H (hour). For example, MDYH treats “2/3/01 10” as the 3rd day of February 2001 at 10:00 am, whereas DMYH treats the same value as the 2nd day of March 2001 at 10:00 am. If fewer numbers are specified than are needed, the numbers are prioritized to satisfy day first, then month, and then year. For example, if you supply only the value 12, it means the 12th day of this month in this year because the day must be specified. If you supply “2 12” it means either February 12 or December 2, depending on if the ordering is “MDYH” or “DMYH.”

## See Also

### Date & Time Information

- [`NSAMPMDesignation`](nsampmdesignation.md) — Key for the value that specifies how the morning and afternoon designations are printed, affecting strings that use the `%p` format specifier. *(deprecated)*
- [`NSDateFormatString`](nsdateformatstring.md) — Key for the format string that specifies how dates are printed using the date format specifiers. *(deprecated)*
- [`NSEarlierTimeDesignations`](nsearliertimedesignations.md) — Key for an array of strings that denote a time in the past. *(deprecated)*
- [`NSHourNameDesignations`](nshournamedesignations.md) — Key for strings that identify the time of day. *(deprecated)*
- [`NSLaterTimeDesignations`](nslatertimedesignations.md) — Key for an array of strings that denote a time in the future. *(deprecated)*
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
