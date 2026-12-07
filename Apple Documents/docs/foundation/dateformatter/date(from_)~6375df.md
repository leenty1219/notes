---
title: "date(from:)"
path: /documentation/foundation/dateformatter/date(from:)
url: https://developer.apple.com/documentation/foundation/dateformatter/date(from:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# date(from:)

*Instance Method*

Returns a date representation of a specified string that the system interprets using the receiver’s current settings.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func date(from string: String) -> Date?
```

## Parameters

- `string`: The string to parse.

## Return Value

A date representation of `string`. If [`date(from:)`](date(from_)~6375df.md) can’t parse the string, returns `nil`.

## Discussion

For more information about using [`DateFormatter`](../dateformatter.md) to convert a string to a date, see [Working With Fixed Format Date Representations](../dateformatter.md#Working-With-Fixed-Format-Date-Representations). For a sample code playground, see [Displaying Human-Friendly Content](../displaying-human-friendly-content.md).

## See Also

### Converting Objects

- [`string(from:)`](string(from_)~d8553b.md) — Returns a string representation of a specified date that the system formats using the receiver’s current settings.
- [`localizedString(from:dateStyle:timeStyle:)`](localizedstring(from_datestyle_timestyle_)~1334e3.md) — Returns a string representation of a specified date, that the system formats for the current locale using the specified date and time styles.
- [`getObjectValue(_:for:range:)`](getobjectvalue(__for_range_)~aa96df.md) — Returns by reference a date representation of a specified string and its date range, as well as a Boolean value that indicates whether the system can parse the string.
