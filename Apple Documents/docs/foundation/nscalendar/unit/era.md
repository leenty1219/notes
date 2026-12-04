---
title: "era"
path: /documentation/foundation/nscalendar/unit/era
url: https://developer.apple.com/documentation/foundation/nscalendar/unit/era
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# era

*Type Property*

Identifier for the era unit.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var era: NSCalendar.Unit { get }
```

## Discussion

The corresponding value is an `NSInteger`. Equal to `kCFCalendarUnitEra`.

## See Also

### Specifying Years and Months

- [`year`](year.md) — Identifier for the year unit.
- [`yearForWeekOfYear`](yearforweekofyear.md) — Identifier for the week-counting year unit.
- [`quarter`](quarter.md) — Identifier for the quarter of the calendar.
- [`month`](month.md) — Identifier for the month unit.
- [`isLeapMonth`](isleapmonth.md) — Identifier for the time zone of a date components object.
