---
title: "gregorianStartDate"
path: /documentation/corefoundation/cfdateformatterkey/gregorianstartdate
url: https://developer.apple.com/documentation/corefoundation/cfdateformatterkey/gregorianstartdate
kind: property
module: Core Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# gregorianStartDate

*Type Property*

Specifies the Gregorian start date property, a CFDate object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static let gregorianStartDate: CFDateFormatterKey!
```

## Discussion

This is used to specify the start date for the Gregorian calendar switch from the Julian calendar. Different locales switched at different times. Normally you should just accept the locale’s default date for the switch.

## See Also

### Constants

- [`isLenient`](islenient.md) — Specifies the lenient property, a CFBoolean object where a true value indicates that the parsing of strings into date or absolute time values will be fuzzy.
- [`timeZone`](timezone.md) — Specifies the time zone property, a CFTimeZone object.
- [`calendarName`](calendarname.md) — Specifies the calendar name, a CFString object.
- [`defaultFormat`](defaultformat.md) — The original format string for the formatter (given the date & time style and locale specified at creation).
- [`twoDigitStartDate`](twodigitstartdate.md) — Specifies the property representing the date from which two-digit years start, a CFDate object.
- [`defaultDate`](defaultdate.md) — Specifies the default date property, a CFDate object.
- [`calendar`](calendar.md) — Specifies the calendar property, a CFCalendar object.
- [`eraSymbols`](erasymbols.md) — Specifies the era symbols property, a CFArray of CFString objects.
- [`monthSymbols`](monthsymbols.md) — Specifies the month symbols property, a CFArray of CFString objects.
- [`shortMonthSymbols`](shortmonthsymbols.md) — Specifies the short month symbols property, a CFArray of CFString objects.
- [`weekdaySymbols`](weekdaysymbols.md) — Specifies the weekday symbols property, a CFArray of CFString objects.
- [`shortWeekdaySymbols`](shortweekdaysymbols.md) — Specifies the short weekday symbols property, a CFArray of CFString objects.
- [`amSymbol`](amsymbol.md) — Specifies the AM symbol property, a CFString object.
- [`pmSymbol`](pmsymbol.md) — Specifies the PM symbol property, a CFString object.
- [`longEraSymbols`](longerasymbols.md) — Specifies the long era symbols property, a CFArray of CFString objects.
