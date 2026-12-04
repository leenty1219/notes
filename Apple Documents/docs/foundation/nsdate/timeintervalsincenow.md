---
title: "timeIntervalSinceNow"
path: /documentation/foundation/nsdate/timeintervalsincenow
url: https://developer.apple.com/documentation/foundation/nsdate/timeintervalsincenow
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# timeIntervalSinceNow

*Instance Property*

The interval between the date object and the current date and time.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var timeIntervalSinceNow: TimeInterval { get }
```

## Discussion

If the date object is earlier than the current date and time, this property’s value is negative.

## See Also

### Getting Time Intervals

- [`timeIntervalSince(_:)`](timeintervalsince(__)~1125cb.md) — Returns the interval between the receiver and another given date.
- [`timeIntervalSinceReferenceDate`](timeintervalsincereferencedate-swift.property.md) — The interval between the date object and 00:00:00 UTC on 1 January 2001.
- [`timeIntervalSince1970`](timeintervalsince1970.md) — The interval between the date object and 00:00:00 UTC on 1 January 1970.
- [`timeIntervalSinceReferenceDate`](timeintervalsincereferencedate-swift.type.property.md) — The interval between 00:00:00 UTC on 1 January 2001 and the current date and time.
- [`NSTimeIntervalSince1970`](../nstimeintervalsince1970.md) — The number of seconds from 1 January 1970 to the reference date, 1 January 2001.
