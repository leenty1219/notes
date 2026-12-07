---
title: "localizedString(for:relativeTo:)"
path: /documentation/foundation/relativedatetimeformatter/localizedstring(for:relativeto:)
url: https://developer.apple.com/documentation/foundation/relativedatetimeformatter/localizedstring(for:relativeto:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# localizedString(for:relativeTo:)

*Instance Method*

Formats the date interval from the reference date to the specified date using the formatter’s calendar.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func localizedString(for date: Date, relativeTo referenceDate: Date) -> String
```

## Parameters

- `date`: The end date of the interval to format.
- `referenceDate`: The start date of the interval to format.

## Return Value

A string that represents the date interval between two dates.

## Discussion

```swift
let tenMinutesAgo = Date(timeIntervalSinceNow: -600)
let twoMintuesAhead = Date(timeIntervalSinceNow: 120)
let formatter = RelativeDateTimeFormatter()
print(formatter.localizedString(for: tenMinutesAgo, relativeTo: twoMintuesAhead))
// Outputs: 12 minutes ago
```

## See Also

### Converting Dates to Formatted Strings

- [`localizedString(from:)`](localizedstring(from_)~ea1b58.md) — Formats a relative time represented by the specified date components.
- [`localizedString(fromTimeInterval:)`](localizedstring(fromtimeinterval_)~ba2b1a.md) — Formats the specified time interval using the formatter’s calendar.
- [`string(for:)`](string(for_)~5fe107.md) — Creates a formatted string for a date relative to the current date and time.
