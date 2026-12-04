---
title: "Publishers.Last"
path: /documentation/combine/publishers/last
url: https://developer.apple.com/documentation/combine/publishers/last
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Last

*Structure*

A publisher that waits until after the stream finishes, and then publishes the last element of the stream.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Last<Upstream> where Upstream : Publisher
```

## Topics

### Creating a last publisher

- [`init(upstream:)`](last/init(upstream_)~de2b56.md) — Creates a publisher that waits until after the stream finishes and then publishes the last element of the stream.

### Declaring supporting types

- [`Publishers.Last.Output`](last/output.md) — The kind of values published by this publisher.
- [`Publishers.Last.Failure`](last/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](last/upstream.md) — The publisher from which this publisher receives elements.

### Comparing publishers

- [`==(_:_:)`](last/==(____)~01cdb1.md) — Returns a Boolean value that indicates whether two publishers are equivalent.

### Default Implementations

- [Equatable Implementations](last/equatable-implementations.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Selecting specific elements

- [`Publishers.First`](first.md) — A publisher that publishes the first element of a stream, then finishes.
- [`Publishers.FirstWhere`](firstwhere.md) — A publisher that only publishes the first element of a stream to satisfy a predicate closure.
- [`Publishers.TryFirstWhere`](tryfirstwhere.md) — A publisher that only publishes the first element of a stream to satisfy a throwing predicate closure.
- [`Publishers.LastWhere`](lastwhere.md) — A publisher that waits until after the stream finishes and then publishes the last element of the stream that satisfies a predicate closure.
- [`Publishers.TryLastWhere`](trylastwhere.md) — A publisher that waits until after the stream finishes and then publishes the last element of the stream that satisfies an error-throwing predicate closure.
- [`Publishers.Output`](output.md) — A publisher that publishes elements specified by a range in the sequence of published elements.
