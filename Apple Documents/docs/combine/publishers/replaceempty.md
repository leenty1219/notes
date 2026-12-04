---
title: "Publishers.ReplaceEmpty"
path: /documentation/combine/publishers/replaceempty
url: https://developer.apple.com/documentation/combine/publishers/replaceempty
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.ReplaceEmpty

*Structure*

A publisher that replaces an empty stream with a provided element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct ReplaceEmpty<Upstream> where Upstream : Publisher
```

## Topics

### Creating a replace empty publisher

- [`init(upstream:output:)`](replaceempty/init(upstream_output_)~2ca786.md) — Creates a publisher that replaces an empty stream with a provided element.

### Declaring supporting types

- [`Publishers.ReplaceEmpty.Output`](replaceempty/output-swift.typealias.md) — The kind of values published by this publisher.
- [`Publishers.ReplaceEmpty.Output`](replaceempty/output-swift.typealias.md) — The kind of values published by this publisher.
- [`Publishers.ReplaceEmpty.Failure`](replaceempty/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](replaceempty/upstream.md) — The publisher from which this publisher receives elements.
- [`output`](replaceempty/output-swift.property.md) — The element to deliver when the upstream publisher finishes without delivering any elements.
- [`output`](replaceempty/output-swift.property.md) — The element to deliver when the upstream publisher finishes without delivering any elements.

### Comparing publishers

- [`==(_:_:)`](replaceempty/==(____)~01cdb1.md) — Returns a Boolean value that indicates whether two publishers are equivalent.

### Default Implementations

- [Equatable Implementations](replaceempty/equatable-implementations.md)

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Filtering elements

- [`Publishers.Filter`](filter.md) — A publisher that republishes all elements that match a provided closure.
- [`Publishers.TryFilter`](tryfilter.md) — A publisher that republishes all elements that match a provided error-throwing closure.
- [`Publishers.CompactMap`](compactmap.md) — A publisher that republishes all non-nil results of calling a closure with each received element.
- [`Publishers.TryCompactMap`](trycompactmap.md) — A publisher that republishes all non-nil results of calling an error-throwing closure with each received element.
- [`Publishers.RemoveDuplicates`](removeduplicates.md) — A publisher that publishes only elements that don’t match the previous element.
- [`Publishers.TryRemoveDuplicates`](tryremoveduplicates.md) — A publisher that publishes only elements that don’t match the previous element, as evaluated by a provided error-throwing closure.
- [`Publishers.ReplaceError`](replaceerror.md) — A publisher that replaces any errors in the stream with a provided element.
