---
title: "Publishers.ReplaceError"
path: /documentation/combine/publishers/replaceerror
url: https://developer.apple.com/documentation/combine/publishers/replaceerror
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.ReplaceError

*Structure*

A publisher that replaces any errors in the stream with a provided element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct ReplaceError<Upstream> where Upstream : Publisher
```

## Topics

### Creating a replace error Publisher

- [`init(upstream:output:)`](replaceerror/init(upstream_output_)~2ca786.md) — Creates a publisher that replaces any errors in the stream with a provided element.

### Declaring supporting types

- [`Publishers.ReplaceError.Output`](replaceerror/output-swift.typealias.md) — The kind of values published by this publisher.
- [`Publishers.ReplaceError.Output`](replaceerror/output-swift.typealias.md) — The kind of values published by this publisher.
- [`Publishers.ReplaceError.Failure`](replaceerror/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](replaceerror/upstream.md) — The publisher from which this publisher receives elements.
- [`output`](replaceerror/output-swift.property.md) — The element with which to replace errors from the upstream publisher.
- [`output`](replaceerror/output-swift.property.md) — The element with which to replace errors from the upstream publisher.

### Comparing publishers

- [`==(_:_:)`](replaceerror/==(____)~01cdb1.md) — Returns a Boolean value that indicates whether two publishers are equivalent.

### Default Implementations

- [Equatable Implementations](replaceerror/equatable-implementations.md)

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
- [`Publishers.ReplaceEmpty`](replaceempty.md) — A publisher that replaces an empty stream with a provided element.
