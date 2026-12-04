---
title: "Publishers.Collect"
path: /documentation/combine/publishers/collect
url: https://developer.apple.com/documentation/combine/publishers/collect
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Collect

*Structure*

A publisher that buffers items.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Collect<Upstream> where Upstream : Publisher
```

## Topics

### Creating a collect publisher

- [`init(upstream:)`](collect/init(upstream_)~de2b56.md) — Creates a publisher that buffers items.

### Declaring supporting types

- [`Publishers.Collect.Output`](collect/output.md) — The kind of values published by this publisher.
- [`Publishers.Collect.Failure`](collect/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](collect/upstream.md) — The publisher that this publisher receives elements from.

### Comparing publishers

- [`==(_:_:)`](collect/==(____)~01cdb1.md) — Returns a Boolean value that indicates whether two publishers are equivalent.

### Default Implementations

- [Equatable Implementations](collect/equatable-implementations.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Reducing elements

- [`Publishers.CollectByCount`](collectbycount.md) — A publisher that buffers a maximum number of items.
- [`Publishers.CollectByTime`](collectbytime.md) — A publisher that buffers and periodically publishes its items.
- [`Publishers.TimeGroupingStrategy`](timegroupingstrategy.md) — A strategy for collecting received elements.
- [`Publishers.IgnoreOutput`](ignoreoutput.md) — A publisher that ignores all upstream elements, but passes along the upstream publisher’s completion state (finished or failed).
- [`Publishers.Reduce`](reduce.md) — A publisher that applies a closure to all received elements and produces an accumulated value when the upstream publisher finishes.
- [`Publishers.TryReduce`](tryreduce.md) — A publisher that applies an error-throwing closure to all received elements and produces an accumulated value when the upstream publisher finishes.
