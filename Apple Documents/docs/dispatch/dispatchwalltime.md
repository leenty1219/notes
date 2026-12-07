---
title: "DispatchWallTime"
path: /documentation/dispatch/dispatchwalltime
url: https://developer.apple.com/documentation/dispatch/dispatchwalltime
kind: struct
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchWallTime

*Structure*

An absolute point in time according to the wall clock, with microsecond precision.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct DispatchWallTime
```

## Topics

### Getting Well-Known Times

- [`now()`](dispatchwalltime/now().md) — Returns the current time.
- [`distantFuture`](dispatchwalltime/distantfuture.md) — A time in the distant future.

### Creating a Dispatch Wall Time Object

- [`init(timespec:)`](dispatchwalltime/init(timespec_)~d6fda2.md) — Creates an absolute time for a specified value.

### Getting the Time

- [`rawValue`](dispatchwalltime/rawvalue.md) — The underlying time value.

### Operator Functions

- [`+(_:_:)`](+(____)-8ylhk~a6bf20.md)
- [`+(_:_:)`](+(____)-8pe6k~6e5cdb.md)
- [`-(_:_:)`](-(____)-6jk71~f70b69.md)
- [`-(_:_:)`](-(____)-50bxr~6c27af.md)

## Relationships

### Conforms To

- [`Comparable`](../swift/comparable.md) — A type that can be compared using the relational operators `<`, `<=`, `>=`, and `>`.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Time Constructs

- [`DispatchTime`](dispatchtime.md) — A point in time relative to the default clock, with nanosecond precision.
- [`DispatchTimeInterval`](dispatchtimeinterval.md) — A number of seconds, millisconds, microseconds, or nanoseconds.
- [`DispatchTimeoutResult`](dispatchtimeoutresult.md) — A result value indicating whether a dispatch operation finished before a specified time.
- [`dispatch_time_t`](dispatch_time_t.md) — An abstract representation of time.
- [`DISPATCH_WALLTIME_NOW`](dispatch_walltime_now.md) — The current time.
- [Wall Time Constants](2963138-wall-time-constants.md) — Constants for wall time values.
