---
title: "distance(to:)"
path: /documentation/foundation/runloop/schedulertimetype/distance(to:)
url: https://developer.apple.com/documentation/foundation/runloop/schedulertimetype/distance(to:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# distance(to:)

*Instance Method*

Returns the distance to another run loop scheduler time.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func distance(to other: RunLoop.SchedulerTimeType) -> RunLoop.SchedulerTimeType.Stride
```

## Parameters

- `other`: Another run loop time.

## Return Value

The time interval between this time and the provided time.

## See Also

### Working with Scheduler Time Intervals

- [`RunLoop.SchedulerTimeType.Stride`](stride.md) — The interval by which run loop times advance.
- [`advanced(by:)`](advanced(by_)~eca6cf.md) — Returns a run loop scheduler time calculated by advancing this instance’s time by the given interval.
