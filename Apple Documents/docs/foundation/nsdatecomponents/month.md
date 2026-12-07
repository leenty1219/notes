---
title: "month"
path: /documentation/foundation/nsdatecomponents/month
url: https://developer.apple.com/documentation/foundation/nsdatecomponents/month
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# month

*Instance Property*

The number of months.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var month: Int { get set }
```

## Discussion

This value is interpreted in the context of the calendar with which it is used—see [Calendars, Date Components, and Calendar Units](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DatesAndTimes/Articles/dtCalendars.html#//apple_ref/doc/uid/TP40003470) in [Date and Time Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DatesAndTimes/DatesAndTimes.html#//apple_ref/doc/uid/10000039i).

## See Also

### Accessing Years and Months

- [`era`](era.md) — The number of eras.
- [`year`](year.md) — The number of years.
- [`yearForWeekOfYear`](yearforweekofyear.md) — The ISO 8601 week-numbering year.
- [`quarter`](quarter.md) — The number of quarters.
- [`isLeapMonth`](isleapmonth.md) — A Boolean value that indicates whether the month is a leap month.
