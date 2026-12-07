---
title: "string(from:)"
path: /documentation/foundation/dateformatter/string(from:)
url: https://developer.apple.com/documentation/foundation/dateformatter/string(from:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(from:)

*Instance Method*

Returns a string representation of a specified date that the system formats using the receiver’s current settings.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(from date: Date) -> String
```

## Parameters

- `date`: The date to format.

## Return Value

A string representation of `date`.

## Discussion

For more information about using [`DateFormatter`](../dateformatter.md) to produce a string representation of a date, see [Working With User-Visible Representations of Dates and Times](../dateformatter.md#Working-With-User-Visible-Representations-of-Dates-and-Times). For a sample code playground, see [Displaying Human-Friendly Content](../displaying-human-friendly-content.md).

## See Also

### Converting Objects

- [`date(from:)`](date(from_)~6375df.md) — Returns a date representation of a specified string that the system interprets using the receiver’s current settings.
- [`localizedString(from:dateStyle:timeStyle:)`](localizedstring(from_datestyle_timestyle_)~1334e3.md) — Returns a string representation of a specified date, that the system formats for the current locale using the specified date and time styles.
- [`getObjectValue(_:for:range:)`](getobjectvalue(__for_range_)~aa96df.md) — Returns by reference a date representation of a specified string and its date range, as well as a Boolean value that indicates whether the system can parse the string.
