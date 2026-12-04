---
title: "DispatchTimeInterval"
path: /documentation/dispatch/dispatchtimeinterval
url: https://developer.apple.com/documentation/dispatch/dispatchtimeinterval
kind: enum
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchTimeInterval

*Enumeration*

A number of seconds, millisconds, microseconds, or nanoseconds.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
enum DispatchTimeInterval
```

## Overview

Use [`DispatchTimeInterval`](dispatchtimeinterval.md) values to specify the interval at which a [`DispatchSourceTimer`](dispatchsourcetimer.md) fires or I/O handlers are invoked for a [`DispatchIO`](dispatchio.md) channel, as well as to increment and decrement [`DispatchTime`](dispatchtime.md) values.

## Topics

### Enumeration Cases

- [`DispatchTimeInterval.seconds(_:)`](dispatchtimeinterval/seconds(__)~4f38ee.md) — A number of seconds.
- [`DispatchTimeInterval.milliseconds(_:)`](dispatchtimeinterval/milliseconds(__)~16f23a.md) — A number of milliseconds.
- [`DispatchTimeInterval.microseconds(_:)`](dispatchtimeinterval/microseconds(__)~59fae7.md) — A number of microseconds.
- [`DispatchTimeInterval.nanoseconds(_:)`](dispatchtimeinterval/nanoseconds(__)~8390c0.md) — A number of nanoseconds.
- [`DispatchTimeInterval.never`](dispatchtimeinterval/never.md) — No interval.

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Time Constructs

- [`DispatchTime`](dispatchtime.md) — A point in time relative to the default clock, with nanosecond precision.
- [`DispatchWallTime`](dispatchwalltime.md) — An absolute point in time according to the wall clock, with microsecond precision.
- [`DispatchTimeoutResult`](dispatchtimeoutresult.md) — A result value indicating whether a dispatch operation finished before a specified time.
- [`dispatch_time_t`](dispatch_time_t.md) — An abstract representation of time.
- [`DISPATCH_WALLTIME_NOW`](dispatch_walltime_now.md) — The current time.
- [Wall Time Constants](2963138-wall-time-constants.md) — Constants for wall time values.
