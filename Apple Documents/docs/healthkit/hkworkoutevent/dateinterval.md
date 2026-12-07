---
title: "dateInterval"
path: /documentation/healthkit/hkworkoutevent/dateinterval
url: https://developer.apple.com/documentation/healthkit/hkworkoutevent/dateinterval
kind: property
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# dateInterval

*Instance Property*

The time and duration of the event.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
var dateInterval: DateInterval { get }
```

## Discussion

Most event types support only date intervals with a zero-length duration. These intervals indicate a single point in time, represented by the interval’s [`startDate`](../../foundation/nsdateinterval/startdate.md) property. Only [`HKWorkoutEventType.lap`](../hkworkouteventtype/lap.md) and [`HKWorkoutEventType.segment`](../hkworkouteventtype/segment.md) event types support intervals with nonzero durations.

## See Also

### Getting property data

- [`type`](type.md) — The type of workout event.
- [`metadata`](metadata.md) — The metadata associated with the workout event.
