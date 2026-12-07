---
title: "Date.Stride"
path: /documentation/foundation/date/stride
url: https://developer.apple.com/documentation/foundation/date/stride
kind: typealias
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Date.Stride

*Type Alias*

A type alias to define the stride of a date.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
typealias Stride = TimeInterval
```

## Discussion

The stride of a Date is a [`TimeInterval`](../timeinterval.md).

## See Also

### Getting Time Intervals

- [`timeIntervalSince(_:)`](timeintervalsince(__)~1125cb.md) — Returns the interval between this date and another given date.
- [`timeIntervalSinceNow`](timeintervalsincenow.md) — The time interval between the date value and the current date and time.
- [`timeIntervalSinceReferenceDate`](timeintervalsincereferencedate-swift.property.md) — The interval between the date value and 00:00:00 UTC on 1 January 2001.
- [`timeIntervalSince1970`](timeintervalsince1970.md) — The interval between the date value and 00:00:00 UTC on 1 January 1970.
- [`timeIntervalSinceReferenceDate`](timeintervalsincereferencedate-swift.type.property.md) — The interval between 00:00:00 UTC on 1 January 2001 and the current date and time.
- [`timeIntervalBetween1970AndReferenceDate`](timeintervalbetween1970andreferencedate.md) — The number of seconds from 1 January 1970 to the reference date, 1 January 2001.
