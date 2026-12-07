---
title: "withDay"
path: /documentation/foundation/iso8601dateformatter/options/withday
url: https://developer.apple.com/documentation/foundation/iso8601dateformatter/options/withday
kind: property
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# withDay

*Type Property*

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
static var withDay: ISO8601DateFormatter.Options { get }
```

## Discussion

The date representation includes the day. The format for day is inferred based on provided options:

- If [`withMonth`](withmonth.md) is specified, `dd` is used.
- If [`withWeekOfYear`](withweekofyear.md) is specified, `ee` is used.
- Otherwise, `DDD` is used.

## See Also

### Constants

- [`withYear`](withyear.md)
- [`withMonth`](withmonth.md)
- [`withWeekOfYear`](withweekofyear.md)
- [`withTime`](withtime.md)
- [`withTimeZone`](withtimezone.md)
- [`withSpaceBetweenDateAndTime`](withspacebetweendateandtime.md)
- [`withDashSeparatorInDate`](withdashseparatorindate.md)
- [`withColonSeparatorInTime`](withcolonseparatorintime.md)
- [`withColonSeparatorInTimeZone`](withcolonseparatorintimezone.md)
- [`withFullDate`](withfulldate.md)
- [`withFullTime`](withfulltime.md)
- [`withInternetDateTime`](withinternetdatetime.md)
