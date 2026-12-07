---
title: "date(withNaturalLanguageString:)"
path: /documentation/foundation/nsdate/date(withnaturallanguagestring:)
url: https://developer.apple.com/documentation/foundation/nsdate/date(withnaturallanguagestring:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10)"
---

# date(withNaturalLanguageString:)

*Type Method*

Creates and returns a date object set to the date and time specified by a given string.

**Availability:** iOS 2.0+ (deprecated 8.0), iPadOS 2.0+ (deprecated 8.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.4+ (deprecated 10.10)

```swift
class func date(withNaturalLanguageString string: String) -> Any?
```

## Parameters

- `string`: A string that contains a colloquial specification of a date, such as “last Tuesday at dinner,” “3pm December 31, 2001,” “12/31/01,” or “31/12/01.”

## Return Value

A new `NSDate` object set to the current date and time specified by `string`.

## Discussion

This method supports only a limited set of colloquial phrases, primarily in English. It may give unexpected results, and its use is strongly discouraged. To create a date object from a string, you should use a date formatter object instead (see [`DateFormatter`](../dateformatter.md) and [Data Formatting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DataFormatting/DataFormatting.html#//apple_ref/doc/uid/10000029i)).

In parsing the string, this method uses the date and time preferences stored in the user’s defaults database. (See [`date(withNaturalLanguageString:locale:)`](date(withnaturallanguagestring_locale_)~42a18c.md) for a list of the specific items used.)

## See Also

### Legacy Operations

- [`date(withNaturalLanguageString:locale:)`](date(withnaturallanguagestring_locale_)~42a18c.md) — Creates and returns a date object set to the date and time specified by a given string. *(deprecated)*
- [`date(with:)`](date(with_)~2b7768.md) — Creates and returns a date object with a date and time value specified by a given string in the international string representation format (`YYYY-MM-DD HH:MM:SS ±HHMM`). *(deprecated)*
- [`init(string:)`](init(string_)~61b880.md) — Returns a date object initialized with a date and time value specified by a given string in the international string representation format. *(deprecated)*
- [`addTimeInterval(_:)`](addtimeinterval(__)~34a568.md) — Returns a new date object that is set to a given number of seconds relative to the receiver. *(deprecated)*
- [`date(withCalendarFormat:timeZone:)`](date(withcalendarformat_timezone_)~40e791.md) — Converts the receiver to a calendar date with a given format string and time zone. *(deprecated)*
- [`description(withCalendarFormat:timeZone:locale:)`](description(withcalendarformat_timezone_locale_)~88204f.md) — Returns a string representation of the date formatted as specified by given conversion specifiers. *(deprecated)*
