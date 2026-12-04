---
title: "description"
path: /documentation/foundation/nsdate/description
url: https://developer.apple.com/documentation/foundation/nsdate/description
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# description

*Instance Property*

A string representation of the date object.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var description: String { get }
```

## Discussion

The representation is useful for debugging only.

There are a number of options to acquire a formatted string for a date including: date formatters (see [`DateFormatter`](../dateformatter.md) and [Data Formatting Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DataFormatting/DataFormatting.html#//apple_ref/doc/uid/10000029i)), and the `NSDate` methods [`description(with:)`](description(with_)~40f07a.md), [`date(withCalendarFormat:timeZone:)`](date(withcalendarformat_timezone_)~40e791.md), and [`description(withCalendarFormat:timeZone:locale:)`](description(withcalendarformat_timezone_locale_)~88204f.md)

## See Also

### Related Documentation

- [`description(withCalendarFormat:timeZone:locale:)`](description(withcalendarformat_timezone_locale_)~88204f.md) — Returns a string representation of the date formatted as specified by given conversion specifiers. *(deprecated)*
- [`date(withCalendarFormat:timeZone:)`](date(withcalendarformat_timezone_)~40e791.md) — Converts the receiver to a calendar date with a given format string and time zone. *(deprecated)*

### Describing Dates

- [`description(with:)`](description(with_)~40f07a.md) — Returns a string representation of the date using the given locale.
- [`customPlaygroundQuickLook`](customplaygroundquicklook.md) — A custom playground Quick Look for this object. *(deprecated)*
