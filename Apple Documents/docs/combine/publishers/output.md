---
title: "Publishers.Output"
path: /documentation/combine/publishers/output
url: https://developer.apple.com/documentation/combine/publishers/output
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Output

*Structure*

A publisher that publishes elements specified by a range in the sequence of published elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Output<Upstream> where Upstream : Publisher
```

## Topics

### Creating an output publisher

- [`init(upstream:range:)`](output/init(upstream_range_)~2286fc.md) — Creates a publisher that publishes elements specified by a range.

### Declaring supporting types

- [`Publishers.Output.Output`](output/output.md) — The kind of values published by this publisher.
- [`Publishers.Output.Failure`](output/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](output/upstream.md) — The publisher from which this publisher receives its elements.
- [`range`](output/range.md) — The range of elements to publish.

### Comparing publishers

- [`==(_:_:)`](output/==(____)~01cdb1.md) — Returns a Boolean value that indicates whether two publishers are equivalent.

### Default Implementations

- [Equatable Implementations](output/equatable-implementations.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Selecting specific elements

- [`Publishers.First`](first.md) — A publisher that publishes the first element of a stream, then finishes.
- [`Publishers.FirstWhere`](firstwhere.md) — A publisher that only publishes the first element of a stream to satisfy a predicate closure.
- [`Publishers.TryFirstWhere`](tryfirstwhere.md) — A publisher that only publishes the first element of a stream to satisfy a throwing predicate closure.
- [`Publishers.Last`](last.md) — A publisher that waits until after the stream finishes, and then publishes the last element of the stream.
- [`Publishers.LastWhere`](lastwhere.md) — A publisher that waits until after the stream finishes and then publishes the last element of the stream that satisfies a predicate closure.
- [`Publishers.TryLastWhere`](trylastwhere.md) — A publisher that waits until after the stream finishes and then publishes the last element of the stream that satisfies an error-throwing predicate closure.
