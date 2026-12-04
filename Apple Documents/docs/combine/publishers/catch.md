---
title: "Publishers.Catch"
path: /documentation/combine/publishers/catch
url: https://developer.apple.com/documentation/combine/publishers/catch
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Catch

*Structure*

A publisher that handles errors from an upstream publisher by replacing the failed publisher with another publisher.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Catch<Upstream, NewPublisher> where Upstream : Publisher, NewPublisher : Publisher, Upstream.Output == NewPublisher.Output
```

## Topics

### Creating a catch publisher

- [`init(upstream:handler:)`](catch/init(upstream_handler_)~7dc63f.md) — Creates a publisher that handles errors from an upstream publisher by replacing the failed publisher with another publisher.

### Declaring supporting types

- [`Publishers.Catch.Output`](catch/output.md) — The kind of values published by this publisher.
- [`Publishers.Catch.Failure`](catch/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](catch/upstream.md) — The publisher from which this publisher receives its elements.
- [`handler`](catch/handler.md) — A closure that accepts the upstream failure as input and returns a publisher to replace the upstream publisher.

## Relationships

### Conforms To

- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Convenience publishers

- [`Publishers.Sequence`](sequence.md) — A publisher that publishes a given sequence of elements.
