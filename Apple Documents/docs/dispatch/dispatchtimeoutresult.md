---
title: "DispatchTimeoutResult"
path: /documentation/dispatch/dispatchtimeoutresult
url: https://developer.apple.com/documentation/dispatch/dispatchtimeoutresult
kind: enum
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchTimeoutResult

*Enumeration*

A result value indicating whether a dispatch operation finished before a specified time.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
@frozen enum DispatchTimeoutResult
```

## Topics

### Enumeration Cases

- [`DispatchTimeoutResult.success`](dispatchtimeoutresult/success.md) — Indicates that a dispatch operation successfully finished before the specified time elapsed.
- [`DispatchTimeoutResult.timedOut`](dispatchtimeoutresult/timedout.md) — Indicates that a dispatch operation failed to finish before the specified time elapsed.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Time Constructs

- [`DispatchTime`](dispatchtime.md) — A point in time relative to the default clock, with nanosecond precision.
- [`DispatchWallTime`](dispatchwalltime.md) — An absolute point in time according to the wall clock, with microsecond precision.
- [`DispatchTimeInterval`](dispatchtimeinterval.md) — A number of seconds, millisconds, microseconds, or nanoseconds.
- [`dispatch_time_t`](dispatch_time_t.md) — An abstract representation of time.
- [`DISPATCH_WALLTIME_NOW`](dispatch_walltime_now.md) — The current time.
- [Wall Time Constants](2963138-wall-time-constants.md) — Constants for wall time values.
