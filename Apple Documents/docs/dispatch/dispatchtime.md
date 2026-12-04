---
title: "DispatchTime"
path: /documentation/dispatch/dispatchtime
url: https://developer.apple.com/documentation/dispatch/dispatchtime
kind: struct
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchTime

*Structure*

A point in time relative to the default clock, with nanosecond precision.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct DispatchTime
```

## Overview

On Apple platforms, the default clock is based on the Mach absolute time unit.

## Topics

### Getting Well-Known Times

- [`now()`](dispatchtime/now().md) — Returns the current time.
- [`distantFuture`](dispatchtime/distantfuture.md) — A time in the distant future.

### Creating a Dispatch Time Object

- [`init(uptimeNanoseconds:)`](dispatchtime/init(uptimenanoseconds_)~382579.md) — Creates a time relative to the amount of time the system has been running.

### Getting the Time

- [`rawValue`](dispatchtime/rawvalue.md) — Returns the underlying time value.
- [`uptimeNanoseconds`](dispatchtime/uptimenanoseconds.md) — Returns the number of nanoseconds since boot, excluding any time the system spent asleep.

### Modifying the Value

- [`advanced(by:)`](dispatchtime/advanced(by_)~eca6cf.md)
- [`distance(to:)`](dispatchtime/distance(to_)~55ea9d.md)

### Operator Functions

- [`+(_:_:)`](+(____)-6fmcc~5a5dd8.md)
- [`+(_:_:)`](+(____)-2dcrq~8bf99a.md)
- [`-(_:_:)`](-(____)-5l4yh~7464e3.md)
- [`-(_:_:)`](-(____)-8usj3~4da57c.md)

## Relationships

### Conforms To

- [`Comparable`](../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Time Constructs

- [`DispatchWallTime`](dispatchwalltime.md) — An absolute point in time according to the wall clock, with microsecond precision.
- [`DispatchTimeInterval`](dispatchtimeinterval.md) — A number of seconds, millisconds, microseconds, or nanoseconds.
- [`DispatchTimeoutResult`](dispatchtimeoutresult.md) — A result value indicating whether a dispatch operation finished before a specified time.
- [`dispatch_time_t`](dispatch_time_t.md) — An abstract representation of time.
- [`DISPATCH_WALLTIME_NOW`](dispatch_walltime_now.md) — The current time.
- [Wall Time Constants](2963138-wall-time-constants.md) — Constants for wall time values.
