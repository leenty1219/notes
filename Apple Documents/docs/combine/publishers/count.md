---
title: "Publishers.Count"
path: /documentation/combine/publishers/count
url: https://developer.apple.com/documentation/combine/publishers/count
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Count

*Structure*

A publisher that publishes the number of elements received from the upstream publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Count<Upstream> where Upstream : Publisher
```

## Topics

### Creating a count Publisher

- [`init(upstream:)`](count/init(upstream_)~de2b56.md) — Creates a publisher that publishes the number of elements received from the upstream publisher.

### Declaring supporting types

- [`Publishers.Count.Output`](count/output.md) — The kind of values published by this publisher.
- [`Publishers.Count.Failure`](count/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](count/upstream.md) — The publisher from which this publisher receives elements.

### Comparing publishers

- [`==(_:_:)`](count/==(____)~01cdb1.md) — Returns a Boolean value that indicates whether two publishers are equivalent. /// - Parameters:

### Default Implementations

- [Equatable Implementations](count/equatable-implementations.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Applying mathematical operations on elements

- [`Publishers.Comparison`](comparison.md) — A publisher that republishes items from another publisher only if each new item is in increasing order from the previously-published item.
- [`Publishers.TryComparison`](trycomparison.md) — A publisher that republishes items from another publisher only if each new item is in increasing order from the previously-published item, and fails if the ordering logic throws an error.
