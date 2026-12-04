---
title: "string(for:)"
path: /documentation/foundation/relativedatetimeformatter/string(for:)
url: https://developer.apple.com/documentation/foundation/relativedatetimeformatter/string(for:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# string(for:)

*Instance Method*

Creates a formatted string for a date relative to the current date and time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func string(for obj: Any?) -> String?
```

## Parameters

- `obj`: A date object to format.

## Return Value

A string that represents the date interval between a date and the current date and time, or `nil` if obj isn’t an instance of [`NSDate`](../nsdate.md).

## Discussion

To determine the relative interval, the formatter uses [`date`](../nsdate/date.md) as the reference date.

## See Also

### Converting Dates to Formatted Strings

- [`localizedString(for:relativeTo:)`](localizedstring(for_relativeto_)~df4f06.md) — Formats the date interval from the reference date to the specified date using the formatter’s calendar.
- [`localizedString(from:)`](localizedstring(from_)~ea1b58.md) — Formats a relative time represented by the specified date components.
- [`localizedString(fromTimeInterval:)`](localizedstring(fromtimeinterval_)~ba2b1a.md) — Formats the specified time interval using the formatter’s calendar.
