---
title: "CFDateFormatterKey"
path: /documentation/corefoundation/cfdateformatterkey
url: https://developer.apple.com/documentation/corefoundation/cfdateformatterkey
kind: struct
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDateFormatterKey

*Structure*

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct CFDateFormatterKey
```

## Topics

### Type Properties

- [`amSymbol`](cfdateformatterkey/amsymbol.md) — Specifies the AM symbol property, a CFString object.
- [`calendar`](cfdateformatterkey/calendar.md) — Specifies the calendar property, a CFCalendar object.
- [`calendarName`](cfdateformatterkey/calendarname.md) — Specifies the calendar name, a CFString object.
- [`defaultDate`](cfdateformatterkey/defaultdate.md) — Specifies the default date property, a CFDate object.
- [`defaultFormat`](cfdateformatterkey/defaultformat.md) — The original format string for the formatter (given the date & time style and locale specified at creation).
- [`doesRelativeDateFormattingKey`](cfdateformatterkey/doesrelativedateformattingkey.md) — Specifies the relative date formatting property, a CFBoolean object.
- [`eraSymbols`](cfdateformatterkey/erasymbols.md) — Specifies the era symbols property, a CFArray of CFString objects.
- [`gregorianStartDate`](cfdateformatterkey/gregorianstartdate.md) — Specifies the Gregorian start date property, a CFDate object.
- [`isLenient`](cfdateformatterkey/islenient.md) — Specifies the lenient property, a CFBoolean object where a true value indicates that the parsing of strings into date or absolute time values will be fuzzy.
- [`longEraSymbols`](cfdateformatterkey/longerasymbols.md) — Specifies the long era symbols property, a CFArray of CFString objects.
- [`monthSymbols`](cfdateformatterkey/monthsymbols.md) — Specifies the month symbols property, a CFArray of CFString objects.
- [`pmSymbol`](cfdateformatterkey/pmsymbol.md) — Specifies the PM symbol property, a CFString object.
- [`quarterSymbols`](cfdateformatterkey/quartersymbols.md) — Specifies the quarter symbols property, a CFArray of CFString objects.
- [`shortMonthSymbols`](cfdateformatterkey/shortmonthsymbols.md) — Specifies the short month symbols property, a CFArray of CFString objects.
- [`shortQuarterSymbols`](cfdateformatterkey/shortquartersymbols.md) — Specifies the short quarter symbols property, a CFArray of CFString objects.
- [`shortStandaloneMonthSymbols`](cfdateformatterkey/shortstandalonemonthsymbols.md) — Specifies the short standalone month symbols property, a CFArray of CFString objects.
- [`shortStandaloneQuarterSymbols`](cfdateformatterkey/shortstandalonequartersymbols.md) — Specifies the short standalone quarter symbols property, a CFArray of CFString objects.
- [`shortStandaloneWeekdaySymbols`](cfdateformatterkey/shortstandaloneweekdaysymbols.md) — Specifies the short standalone weekday symbols property, a CFArray of CFString objects.
- [`shortWeekdaySymbols`](cfdateformatterkey/shortweekdaysymbols.md) — Specifies the short weekday symbols property, a CFArray of CFString objects.
- [`standaloneMonthSymbols`](cfdateformatterkey/standalonemonthsymbols.md) — Specifies the standalone month symbols property, a CFArray of CFString objects.
- [`standaloneQuarterSymbols`](cfdateformatterkey/standalonequartersymbols.md) — Specifies the standalone quarter symbols property, a CFArray of CFString objects.
- [`standaloneWeekdaySymbols`](cfdateformatterkey/standaloneweekdaysymbols.md) — Specifies the standalone weekday symbols property, a CFArray of CFString objects.
- [`timeZone`](cfdateformatterkey/timezone.md) — Specifies the time zone property, a CFTimeZone object.
- [`twoDigitStartDate`](cfdateformatterkey/twodigitstartdate.md) — Specifies the property representing the date from which two-digit years start, a CFDate object.
- [`veryShortMonthSymbols`](cfdateformatterkey/veryshortmonthsymbols.md) — Specifies the very short month symbols property, a CFArray of CFString objects.
- [`veryShortStandaloneMonthSymbols`](cfdateformatterkey/veryshortstandalonemonthsymbols.md) — Specifies the very short standalone month symbols property, a CFArray of CFString objects.
- [`veryShortStandaloneWeekdaySymbols`](cfdateformatterkey/veryshortstandaloneweekdaysymbols.md) — Specifies the very short standalone weekday symbols property, a CFArray of CFString objects.
- [`veryShortWeekdaySymbols`](cfdateformatterkey/veryshortweekdaysymbols.md) — Specifies the very short weekday symbols property, a CFArray of CFString objects.
- [`weekdaySymbols`](cfdateformatterkey/weekdaysymbols.md) — Specifies the weekday symbols property, a CFArray of CFString objects.

### Initializers

- [`init(rawValue:)`](cfdateformatterkey/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Data Types

- [`CFAllocatorTypeID`](cfallocatortypeid.md)
- [`CFCalendarIdentifier`](cfcalendaridentifier.md)
- [`CFErrorDomain`](cferrordomain.md)
- [`CFLocaleIdentifier`](cflocaleidentifier.md)
- [`CFLocaleKey`](cflocalekey.md)
- [`CFNotificationName`](cfnotificationname.md)
- [`CFNumberFormatterKey`](cfnumberformatterkey.md)
- [`CFRunLoopMode`](cfrunloopmode.md)
- [`CFStreamPropertyKey`](cfstreampropertykey.md)
- [`CFTypeRef`](cftyperef.md) — An untyped “generic” reference to any Core Foundation object.
