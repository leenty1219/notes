---
title: "withYear"
path: /documentation/foundation/iso8601dateformatter/options/withyear
url: https://developer.apple.com/documentation/foundation/iso8601dateformatter/options/withyear
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# withYear

*Type Property*

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
static var withYear: ISO8601DateFormatter.Options { get }
```

## Discussion

The date representation includes the year. The format for year is inferred based on the other specified options.

- If [`withWeekOfYear`](withweekofyear.md) is specified, `YYYY` is used.
- Otherwise, `yyyy` is used.

## See Also

### Constants

- [`withMonth`](withmonth.md)
- [`withWeekOfYear`](withweekofyear.md)
- [`withDay`](withday.md)
- [`withTime`](withtime.md)
- [`withTimeZone`](withtimezone.md)
- [`withSpaceBetweenDateAndTime`](withspacebetweendateandtime.md)
- [`withDashSeparatorInDate`](withdashseparatorindate.md)
- [`withColonSeparatorInTime`](withcolonseparatorintime.md)
- [`withColonSeparatorInTimeZone`](withcolonseparatorintimezone.md)
- [`withFullDate`](withfulldate.md)
- [`withFullTime`](withfulltime.md)
- [`withInternetDateTime`](withinternetdatetime.md)
