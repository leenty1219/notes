---
title: "year"
path: /documentation/foundation/nscalendar/unit/year
url: https://developer.apple.com/documentation/foundation/nscalendar/unit/year
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# year

*Type Property*

Identifier for the year unit.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var year: NSCalendar.Unit { get }
```

## Discussion

The corresponding value is an `NSInteger`. Equal to `kCFCalendarUnitYear`.

## See Also

### Specifying Years and Months

- [`era`](era.md) — Identifier for the era unit.
- [`yearForWeekOfYear`](yearforweekofyear.md) — Identifier for the week-counting year unit.
- [`quarter`](quarter.md) — Identifier for the quarter of the calendar.
- [`month`](month.md) — Identifier for the month unit.
- [`isLeapMonth`](isleapmonth.md) — Identifier for the time zone of a date components object.
