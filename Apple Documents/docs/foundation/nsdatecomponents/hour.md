---
title: "hour"
path: /documentation/foundation/nsdatecomponents/hour
url: https://developer.apple.com/documentation/foundation/nsdatecomponents/hour
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# hour

*Instance Property*

The number of hour units for the receiver.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var hour: Int { get set }
```

## Discussion

This value is interpreted in the context of the calendar with which it is used—see [Calendars, Date Components, and Calendar Units](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DatesAndTimes/Articles/dtCalendars.html#//apple_ref/doc/uid/TP40003470) in [Date and Time Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DatesAndTimes/DatesAndTimes.html#//apple_ref/doc/uid/10000039i).

## See Also

### Accessing Hours and Seconds

- [`minute`](minute.md) — The number of minute units for the receiver.
- [`second`](second.md) — The number of second units for the receiver.
- [`nanosecond`](nanosecond.md) — The number of nanosecond units for the receiver.
