---
title: "timeIntervalSinceNow"
path: /documentation/foundation/date/timeintervalsincenow
url: https://developer.apple.com/documentation/foundation/date/timeintervalsincenow
kind: property
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# timeIntervalSinceNow

*Instance Property*

The time interval between the date value and the current date and time.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var timeIntervalSinceNow: TimeInterval { get }
```

## Discussion

If the date is earlier than the current date and time, this property’s value is negative.

## See Also

### Getting Time Intervals

- [`timeIntervalSince(_:)`](timeintervalsince(__)~1125cb.md) — Returns the interval between this date and another given date.
- [`timeIntervalSinceReferenceDate`](timeintervalsincereferencedate-swift.property.md) — The interval between the date value and 00:00:00 UTC on 1 January 2001.
- [`timeIntervalSince1970`](timeintervalsince1970.md) — The interval between the date value and 00:00:00 UTC on 1 January 1970.
- [`timeIntervalSinceReferenceDate`](timeintervalsincereferencedate-swift.type.property.md) — The interval between 00:00:00 UTC on 1 January 2001 and the current date and time.
- [`timeIntervalBetween1970AndReferenceDate`](timeintervalbetween1970andreferencedate.md) — The number of seconds from 1 January 1970 to the reference date, 1 January 2001.
- [`Date.Stride`](stride.md) — A type alias to define the stride of a date.
