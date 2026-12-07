---
title: "Publishers.TryMap"
path: /documentation/combine/publishers/trymap
url: https://developer.apple.com/documentation/combine/publishers/trymap
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.TryMap

*Structure*

A publisher that transforms all elements from the upstream publisher with a provided error-throwing closure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct TryMap<Upstream, Output> where Upstream : Publisher
```

## Topics

### Creating a try-map publisher

- [`init(upstream:transform:)`](trymap/init(upstream_transform_)~626bfe.md) — Creates a publisher that transforms all elements from the upstream publisher with a provided error-throwing closure.

### Declaring supporting types

- [`Publishers.Output`](output.md) — A publisher that publishes elements specified by a range in the sequence of published elements.
- [`Publishers.TryMap.Failure`](trymap/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](trymap/upstream.md) — The publisher from which this publisher receives elements.
- [`transform`](trymap/transform.md) — The error-throwing closure that transforms elements from the upstream publisher.

### Instance Methods

- [`map(_:)`](trymap/map(__)~d86dda.md)
- [`tryMap(_:)`](trymap/trymap(__)~008ea3.md)

## Relationships

### Conforms To

- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Mapping elements

- [`Publishers.Map`](map.md) — A publisher that transforms all elements from the upstream publisher with a provided closure.
- [`Publishers.MapError`](maperror.md) — A publisher that converts any failure from the upstream publisher into a new error.
- [`Publishers.Scan`](scan.md) — A publisher that transforms elements from the upstream publisher by providing the current element to a closure along with the last value returned by the closure.
- [`Publishers.TryScan`](tryscan.md) — A publisher that transforms elements from the upstream publisher by providing the current element to a failable closure along with the last value returned by the closure.
- [`Publishers.SetFailureType`](setfailuretype.md) — A publisher that appears to send a specified failure type.
