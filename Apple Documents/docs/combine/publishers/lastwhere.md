---
title: "Publishers.LastWhere"
path: /documentation/combine/publishers/lastwhere
url: https://developer.apple.com/documentation/combine/publishers/lastwhere
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.LastWhere

*Structure*

A publisher that waits until after the stream finishes and then publishes the last element of the stream that satisfies a predicate closure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct LastWhere<Upstream> where Upstream : Publisher
```

## Topics

### Creating a last-where Publisher

- [`init(upstream:predicate:)`](lastwhere/init(upstream_predicate_)~b15b6d.md) — Creates a publisher that waits until after the stream finishes and then publishes the last element of the stream that satisfies a predicate closure.

### Declaring supporting types

- [`Publishers.LastWhere.Output`](lastwhere/output.md) — The kind of values published by this publisher.
- [`Publishers.LastWhere.Failure`](lastwhere/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](lastwhere/upstream.md) — The publisher from which this publisher receives elements.
- [`predicate`](lastwhere/predicate.md) — The closure that determines whether to publish an element.

## Relationships

### Conforms To

- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Selecting specific elements

- [`Publishers.First`](first.md) — A publisher that publishes the first element of a stream, then finishes.
- [`Publishers.FirstWhere`](firstwhere.md) — A publisher that only publishes the first element of a stream to satisfy a predicate closure.
- [`Publishers.TryFirstWhere`](tryfirstwhere.md) — A publisher that only publishes the first element of a stream to satisfy a throwing predicate closure.
- [`Publishers.Last`](last.md) — A publisher that waits until after the stream finishes, and then publishes the last element of the stream.
- [`Publishers.TryLastWhere`](trylastwhere.md) — A publisher that waits until after the stream finishes and then publishes the last element of the stream that satisfies an error-throwing predicate closure.
- [`Publishers.Output`](output.md) — A publisher that publishes elements specified by a range in the sequence of published elements.
