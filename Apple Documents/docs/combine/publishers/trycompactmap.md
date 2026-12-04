---
title: "Publishers.TryCompactMap"
path: /documentation/combine/publishers/trycompactmap
url: https://developer.apple.com/documentation/combine/publishers/trycompactmap
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.TryCompactMap

*Structure*

A publisher that republishes all non-nil results of calling an error-throwing closure with each received element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct TryCompactMap<Upstream, Output> where Upstream : Publisher
```

## Topics

### Creating a try-compact-map Publisher

- [`init(upstream:transform:)`](trycompactmap/init(upstream_transform_)~626bfe.md)

### Mapping elements

- [`compactMap(_:)`](trycompactmap/compactmap(__)~a27cf7.md)

### Declaring supporting types

- [`Publishers.Output`](output.md) — A publisher that publishes elements specified by a range in the sequence of published elements.
- [`Publishers.TryCompactMap.Failure`](trycompactmap/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](trycompactmap/upstream.md) — The publisher from which this publisher receives elements.
- [`transform`](trycompactmap/transform.md) — An error-throwing closure that receives values from the upstream publisher and returns optional values.

## Relationships

### Conforms To

- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Filtering elements

- [`Publishers.Filter`](filter.md) — A publisher that republishes all elements that match a provided closure.
- [`Publishers.TryFilter`](tryfilter.md) — A publisher that republishes all elements that match a provided error-throwing closure.
- [`Publishers.CompactMap`](compactmap.md) — A publisher that republishes all non-nil results of calling a closure with each received element.
- [`Publishers.RemoveDuplicates`](removeduplicates.md) — A publisher that publishes only elements that don’t match the previous element.
- [`Publishers.TryRemoveDuplicates`](tryremoveduplicates.md) — A publisher that publishes only elements that don’t match the previous element, as evaluated by a provided error-throwing closure.
- [`Publishers.ReplaceEmpty`](replaceempty.md) — A publisher that replaces an empty stream with a provided element.
- [`Publishers.ReplaceError`](replaceerror.md) — A publisher that replaces any errors in the stream with a provided element.
