---
title: "date(withCalendarFormat:timeZone:)"
path: /documentation/foundation/nsdate/date(withcalendarformat:timezone:)
url: https://developer.apple.com/documentation/foundation/nsdate/date(withcalendarformat:timezone:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10)"
---

# date(withCalendarFormat:timeZone:)

*Instance Method*

Converts the receiver to a calendar date with a given format string and time zone.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10)

```swift
func date(withCalendarFormat format: String?, timeZone aTimeZone: TimeZone?) -> NSCalendarDate
```

## Parameters

- `format`: The format for the returned string (see Date and Number Formatters in OS X v10.0 to 10.3 for a discussion of how to create the format string). Pass `nil` to use the default format string, “`%Y-%m-%d %H:%M:%S %z`” (this conforms to the international format `YYYY-MM-DD HH:MM:SS ±HHMM`.)
- `aTimeZone`: The time zone for the new calendar date. Pass `nil` to use the default time zone—specific to the current locale.

## Return Value

A new [`NSCalendarDate`](../nscalendardate.md) object bound to `format` and the time zone `aTimeZone`.

## See Also

### Legacy Operations

- [`date(withNaturalLanguageString:)`](date(withnaturallanguagestring_)~8b25e8.md) — Creates and returns a date object set to the date and time specified by a given string. *(deprecated)*
- [`date(withNaturalLanguageString:locale:)`](date(withnaturallanguagestring_locale_)~42a18c.md) — Creates and returns a date object set to the date and time specified by a given string. *(deprecated)*
- [`date(with:)`](date(with_)~2b7768.md) — Creates and returns a date object with a date and time value specified by a given string in the international string representation format (`YYYY-MM-DD HH:MM:SS ±HHMM`). *(deprecated)*
- [`init(string:)`](init(string_)~61b880.md) — Returns a date object initialized with a date and time value specified by a given string in the international string representation format. *(deprecated)*
- [`addTimeInterval(_:)`](addtimeinterval(__)~34a568.md) — Returns a new date object that is set to a given number of seconds relative to the receiver. *(deprecated)*
- [`description(withCalendarFormat:timeZone:locale:)`](description(withcalendarformat_timezone_locale_)~88204f.md) — Returns a string representation of the date formatted as specified by given conversion specifiers. *(deprecated)*
