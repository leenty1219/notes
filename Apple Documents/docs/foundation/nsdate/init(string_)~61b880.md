---
title: "init(string:)"
path: /documentation/foundation/nsdate/init(string:)
url: https://developer.apple.com/documentation/foundation/nsdate/init(string:)
kind: init
module: Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10)"
---

# init(string:)

*Initializer*

Returns a date object initialized with a date and time value specified by a given string in the international string representation format.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10)

```swift
convenience init?(string description: String)
```

## Parameters

- `description`: A string that specifies a date and time value in the international string representation format—`YYYY-MM-DD HH:MM:SS ±HHMM`, where `±HHMM` is a time zone offset in hours and minutes from UTC (for example, “`2001-03-24 10:45:32 +0600`”).

  You must specify all fields of the format string, including the time zone offset, which must have a plus or minus sign prefix.

## Return Value

An `NSDate` object initialized with a date and time value specified by `aString`.

## See Also

### Related Documentation

- [`description`](description.md) — A string representation of the date object.

### Legacy Operations

- [`date(withNaturalLanguageString:)`](date(withnaturallanguagestring_)~8b25e8.md) — Creates and returns a date object set to the date and time specified by a given string. *(deprecated)*
- [`date(withNaturalLanguageString:locale:)`](date(withnaturallanguagestring_locale_)~42a18c.md) — Creates and returns a date object set to the date and time specified by a given string. *(deprecated)*
- [`date(with:)`](date(with_)~2b7768.md) — Creates and returns a date object with a date and time value specified by a given string in the international string representation format (`YYYY-MM-DD HH:MM:SS ±HHMM`). *(deprecated)*
- [`addTimeInterval(_:)`](addtimeinterval(__)~34a568.md) — Returns a new date object that is set to a given number of seconds relative to the receiver. *(deprecated)*
- [`date(withCalendarFormat:timeZone:)`](date(withcalendarformat_timezone_)~40e791.md) — Converts the receiver to a calendar date with a given format string and time zone. *(deprecated)*
- [`description(withCalendarFormat:timeZone:locale:)`](description(withcalendarformat_timezone_locale_)~88204f.md) — Returns a string representation of the date formatted as specified by given conversion specifiers. *(deprecated)*
