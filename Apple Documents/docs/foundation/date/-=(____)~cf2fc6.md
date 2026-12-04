---
title: "-=(_:_:)"
path: /documentation/foundation/date/-=(_:_:)
url: https://developer.apple.com/documentation/foundation/date/-=(_:_:)
kind: op
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# -=(_:_:)

*Operator*

Subtract a `TimeInterval` from a `Date`.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
static func -= (lhs: inout Date, rhs: TimeInterval)
```

## Discussion

> **Warning**
>
> This only adjusts an absolute value. If you wish to add calendrical concepts like hours, days, months then you must use a `Calendar`. That will take into account complexities like daylight saving time, months with different numbers of days, and more.

## See Also

### Adding or Subtracting a Time Interval

- [`addTimeInterval(_:)`](addtimeinterval(__)~34a568.md) — Adds a time interval to this date.
- [`addingTimeInterval(_:)`](addingtimeinterval(__)~412366.md) — Creates a new date value by adding a time interval to this date.
- [`advanced(by:)`](advanced(by_)~eca6cf.md) — Returns a date offset the specified time interval from this date.
- [`+(_:_:)`](+(____)~18b903.md) — Returns a date with a specified amount of time added to it.
- [`+=(_:_:)`](+=(____)~89f1d4.md) — Adds a time interval to a date.
- [`-(_:_:)`](-(____)~1104cb.md) — Returns a `Date` with a specified amount of time subtracted from it.
