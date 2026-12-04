---
title: "DISPATCH_WALLTIME_NOW"
path: /documentation/dispatch/dispatch_walltime_now
url: https://developer.apple.com/documentation/dispatch/dispatch_walltime_now
kind: var
module: Dispatch
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# DISPATCH_WALLTIME_NOW

*Global Variable*

The current time.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
var DISPATCH_WALLTIME_NOW: UInt { get }
```

## See Also

### Time Constructs

- [`DispatchTime`](dispatchtime.md) — A point in time relative to the default clock, with nanosecond precision.
- [`DispatchWallTime`](dispatchwalltime.md) — An absolute point in time according to the wall clock, with microsecond precision.
- [`DispatchTimeInterval`](dispatchtimeinterval.md) — A number of seconds, millisconds, microseconds, or nanoseconds.
- [`DispatchTimeoutResult`](dispatchtimeoutresult.md) — A result value indicating whether a dispatch operation finished before a specified time.
- [`dispatch_time_t`](dispatch_time_t.md) — An abstract representation of time.
- [Wall Time Constants](2963138-wall-time-constants.md) — Constants for wall time values.
