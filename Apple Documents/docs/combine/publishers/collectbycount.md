---
title: "Publishers.CollectByCount"
path: /documentation/combine/publishers/collectbycount
url: https://developer.apple.com/documentation/combine/publishers/collectbycount
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.CollectByCount

*Structure*

A publisher that buffers a maximum number of items.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct CollectByCount<Upstream> where Upstream : Publisher
```

## Topics

### Creating a collect by count publisher

- [`init(upstream:count:)`](collectbycount/init(upstream_count_)~13a9e4.md) — Creates a publisher that buffers a maximum number of items.

### Declaring supporting types

- [`Publishers.CollectByCount.Output`](collectbycount/output.md) — The kind of values published by this publisher.
- [`Publishers.CollectByCount.Failure`](collectbycount/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](collectbycount/upstream.md) — The publisher that this publisher receives elements from.
- [`count`](collectbycount/count.md) — The maximum number of received elements to buffer before publishing.

### Comparing publishers

- [`==(_:_:)`](collectbycount/==(____)~01cdb1.md) — Returns a Boolean value that indicates whether two publishers are equivalent.

### Default Implementations

- [Equatable Implementations](collectbycount/equatable-implementations.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Reducing elements

- [`Publishers.Collect`](collect.md) — A publisher that buffers items.
- [`Publishers.CollectByTime`](collectbytime.md) — A publisher that buffers and periodically publishes its items.
- [`Publishers.TimeGroupingStrategy`](timegroupingstrategy.md) — A strategy for collecting received elements.
- [`Publishers.IgnoreOutput`](ignoreoutput.md) — A publisher that ignores all upstream elements, but passes along the upstream publisher’s completion state (finished or failed).
- [`Publishers.Reduce`](reduce.md) — A publisher that applies a closure to all received elements and produces an accumulated value when the upstream publisher finishes.
- [`Publishers.TryReduce`](tryreduce.md) — A publisher that applies an error-throwing closure to all received elements and produces an accumulated value when the upstream publisher finishes.
