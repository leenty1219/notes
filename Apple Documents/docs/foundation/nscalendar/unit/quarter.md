---
title: "quarter"
path: /documentation/foundation/nscalendar/unit/quarter
url: https://developer.apple.com/documentation/foundation/nscalendar/unit/quarter
kind: property
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# quarter

*Type Property*

Identifier for the quarter of the calendar.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static var quarter: NSCalendar.Unit { get }
```

## Discussion

The corresponding value is an `NSInteger`. Equal to `kCFCalendarUnitQuarter`.

> **Important**
>
>  The `NSCalendarUnitQuarter` unit is largely unimplemented, and is not recommended for use.

## See Also

### Specifying Years and Months

- [`era`](era.md) — Identifier for the era unit.
- [`year`](year.md) — Identifier for the year unit.
- [`yearForWeekOfYear`](yearforweekofyear.md) — Identifier for the week-counting year unit.
- [`month`](month.md) — Identifier for the month unit.
- [`isLeapMonth`](isleapmonth.md) — Identifier for the time zone of a date components object.
