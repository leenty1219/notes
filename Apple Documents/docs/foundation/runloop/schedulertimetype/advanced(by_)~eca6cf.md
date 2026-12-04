---
title: "advanced(by:)"
path: /documentation/foundation/runloop/schedulertimetype/advanced(by:)
url: https://developer.apple.com/documentation/foundation/runloop/schedulertimetype/advanced(by:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# advanced(by:)

*Instance Method*

Returns a run loop scheduler time calculated by advancing this instance’s time by the given interval.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func advanced(by n: RunLoop.SchedulerTimeType.Stride) -> RunLoop.SchedulerTimeType
```

## Parameters

- `n`: A time interval to advance.

## Return Value

A dispatch queue time advanced by the given interval from this instance’s time.

## See Also

### Working with Scheduler Time Intervals

- [`RunLoop.SchedulerTimeType.Stride`](stride.md) — The interval by which run loop times advance.
- [`distance(to:)`](distance(to_)~55ea9d.md) — Returns the distance to another run loop scheduler time.
