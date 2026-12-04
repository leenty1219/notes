---
title: "Fail"
path: /documentation/combine/fail
url: https://developer.apple.com/documentation/combine/fail
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Fail

*Structure*

A publisher that immediately terminates with the specified error.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Fail<Output, Failure> where Failure : Error
```

## Topics

### Creating a fail publisher

- [`init(error:)`](fail/init(error_)~7dafa1.md) — Creates a publisher that immediately terminates with the specified failure.
- [`init(outputType:failure:)`](fail/init(outputtype_failure_)~762fdb.md) — Creates publisher with the given output type, that immediately terminates with the specified failure.

### Inspecting publisher properties

- [`error`](fail/error.md) — The failure to send when terminating the publisher.

### Comparing publishers

- [`==(_:_:)`](fail/==(____)~01cdb1.md) — Returns a Boolean value that indicates whether two publishers are equivalent.

### Default Implementations

- [Equatable Implementations](fail/equatable-implementations.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Publisher`](publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Convenience Publishers

- [`Future`](future.md) — A publisher that eventually produces a single value and then finishes or fails.
- [`Just`](just.md) — A publisher that emits an output to each subscriber just once, and then finishes.
- [`Deferred`](deferred.md) — A publisher that awaits subscription before running the supplied closure to create a publisher for the new subscriber.
- [`Empty`](empty.md) — A publisher that never publishes any values, and optionally finishes immediately.
- [`Record`](record.md) — A publisher that allows for recording a series of inputs and a completion, for later playback to each subscriber.
