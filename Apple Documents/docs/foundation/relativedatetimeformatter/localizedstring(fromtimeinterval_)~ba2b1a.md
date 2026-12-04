---
title: "localizedString(fromTimeInterval:)"
path: /documentation/foundation/relativedatetimeformatter/localizedstring(fromtimeinterval:)
url: https://developer.apple.com/documentation/foundation/relativedatetimeformatter/localizedstring(fromtimeinterval:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# localizedString(fromTimeInterval:)

*Instance Method*

Formats the specified time interval using the formatter’s calendar.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func localizedString(fromTimeInterval timeInterval: TimeInterval) -> String
```

## Parameters

- `timeInterval`: The time interval to format.

## Return Value

A string that represents the formatted time interval.

## Discussion

The formatter interprets a negative time interval as a date in the past.

```swift
let formatter = RelativeDateTimeFormatter()
print(formatter.localizedString(fromTimeInterval: -120))
// Outputs:  2 minutes ago
```

## See Also

### Converting Dates to Formatted Strings

- [`localizedString(for:relativeTo:)`](localizedstring(for_relativeto_)~df4f06.md) — Formats the date interval from the reference date to the specified date using the formatter’s calendar.
- [`localizedString(from:)`](localizedstring(from_)~ea1b58.md) — Formats a relative time represented by the specified date components.
- [`string(for:)`](string(for_)~5fe107.md) — Creates a formatted string for a date relative to the current date and time.
