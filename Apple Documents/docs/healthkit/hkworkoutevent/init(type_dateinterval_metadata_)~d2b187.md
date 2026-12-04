---
title: "init(type:dateInterval:metadata:)"
path: /documentation/healthkit/hkworkoutevent/init(type:dateinterval:metadata:)
url: https://developer.apple.com/documentation/healthkit/hkworkoutevent/init(type:dateinterval:metadata:)
kind: init
module: HealthKit
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+"
---

# init(type:dateInterval:metadata:)

*Initializer*

Instantiates and returns a new workout event with the specified type, date interval, and metadata.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 4.0+

```swift
convenience init(type: HKWorkoutEventType, dateInterval: DateInterval, metadata: [String : Any]?)
```

## Parameters

- `type`: The type of workout event. For a description of possible events, see [`HKWorkoutEventType`](../hkworkouteventtype.md).
- `dateInterval`: Most event types support only date intervals with a zero-length duration. These intervals indicate a single point in time, represented by the interval’s [`startDate`](../../foundation/nsdateinterval/startdate.md) property. Only [`HKWorkoutEventType.lap`](../hkworkouteventtype/lap.md) and [`HKWorkoutEventType.segment`](../hkworkouteventtype/segment.md) event types support intervals with nonzero durations.
- `metadata`: The metadata associated with the workout event.

## Return Value

A new workout event.
