---
title: "timeIntervalSinceReferenceDate"
path: /documentation/foundation/nsdate/timeintervalsincereferencedate-swift.type.property
url: https://developer.apple.com/documentation/foundation/nsdate/timeintervalsincereferencedate-swift.type.property
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# timeIntervalSinceReferenceDate

*Type Property*

The interval between 00:00:00 UTC on 1 January 2001 and the current date and time.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class var timeIntervalSinceReferenceDate: TimeInterval { get }
```

## Return Value

The interval between the system’s absolute reference date (00:00:00 UTC on 1 January 2001) and the current date and time.

## Discussion

This method is the primitive method for [`NSDate`](../nsdate.md). If you subclass [`NSDate`](../nsdate.md), you must override this method with your own implementation for it.

## See Also

### Getting Time Intervals

- [`timeIntervalSince(_:)`](timeintervalsince(__)~1125cb.md) — Returns the interval between the receiver and another given date.
- [`timeIntervalSinceNow`](timeintervalsincenow.md) — The interval between the date object and the current date and time.
- [`timeIntervalSinceReferenceDate`](timeintervalsincereferencedate-swift.property.md) — The interval between the date object and 00:00:00 UTC on 1 January 2001.
- [`timeIntervalSince1970`](timeintervalsince1970.md) — The interval between the date object and 00:00:00 UTC on 1 January 1970.
- [`NSTimeIntervalSince1970`](../nstimeintervalsince1970.md) — The number of seconds from 1 January 1970 to the reference date, 1 January 2001.
