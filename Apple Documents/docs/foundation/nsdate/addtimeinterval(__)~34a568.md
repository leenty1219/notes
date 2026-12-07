---
title: "addTimeInterval(_:)"
path: /documentation/foundation/nsdate/addtimeinterval(_:)
url: https://developer.apple.com/documentation/foundation/nsdate/addtimeinterval(_:)
kind: method
module: Foundation
platforms: "iOS 2.0+ (deprecated 4.0), iPadOS 2.0+ (deprecated 4.0), Mac Catalyst 2.0+ (deprecated 4.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)"
---

# addTimeInterval(_:)

*Instance Method*

Returns a new date object that is set to a given number of seconds relative to the receiver.

**Availability:** iOS 2.0+ (deprecated 4.0), iPadOS 2.0+ (deprecated 4.0), Mac Catalyst 2.0+ (deprecated 4.0), tvOS 9.0+ (deprecated 9.0), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 2.0)

```swift
func addTimeInterval(_ seconds: TimeInterval) -> Any
```

## Parameters

- `seconds`: The number of seconds to add to the receiver. Use a negative value for seconds to have the returned object specify a date before the receiver.

## Return Value

A new [`NSDate`](../nsdate.md) object that is set to `seconds` seconds relative to the receiver. The date returned might have a representation different from the receiver’s.

## See Also

### Related Documentation

- [`addingTimeInterval(_:)`](addingtimeinterval(__)~412366.md) — Returns a new date object that is set to a given number of seconds relative to the receiver.
- [`timeIntervalSince(_:)`](timeintervalsince(__)~1125cb.md) — Returns the interval between the receiver and another given date.

### Legacy Operations

- [`date(withNaturalLanguageString:)`](date(withnaturallanguagestring_)~8b25e8.md) — Creates and returns a date object set to the date and time specified by a given string. *(deprecated)*
- [`date(withNaturalLanguageString:locale:)`](date(withnaturallanguagestring_locale_)~42a18c.md) — Creates and returns a date object set to the date and time specified by a given string. *(deprecated)*
- [`date(with:)`](date(with_)~2b7768.md) — Creates and returns a date object with a date and time value specified by a given string in the international string representation format (`YYYY-MM-DD HH:MM:SS ±HHMM`). *(deprecated)*
- [`init(string:)`](init(string_)~61b880.md) — Returns a date object initialized with a date and time value specified by a given string in the international string representation format. *(deprecated)*
- [`date(withCalendarFormat:timeZone:)`](date(withcalendarformat_timezone_)~40e791.md) — Converts the receiver to a calendar date with a given format string and time zone. *(deprecated)*
- [`description(withCalendarFormat:timeZone:locale:)`](description(withcalendarformat_timezone_locale_)~88204f.md) — Returns a string representation of the date formatted as specified by given conversion specifiers. *(deprecated)*
