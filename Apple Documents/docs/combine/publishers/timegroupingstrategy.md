---
title: "Publishers.TimeGroupingStrategy"
path: /documentation/combine/publishers/timegroupingstrategy
url: https://developer.apple.com/documentation/combine/publishers/timegroupingstrategy
kind: enum
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.TimeGroupingStrategy

*Enumeration*

A strategy for collecting received elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum TimeGroupingStrategy<Context> where Context : Scheduler
```

## Topics

### Time groupings

- [`Publishers.TimeGroupingStrategy.byTime(_:_:)`](timegroupingstrategy/bytime(____)~5a0048.md) — A grouping that collects and periodically publishes items.
- [`Publishers.TimeGroupingStrategy.byTimeOrCount(_:_:_:)`](timegroupingstrategy/bytimeorcount(______)~3620de.md) — A grouping that collects and publishes items periodically or when a buffer reaches a maximum size.

## See Also

### Reducing elements

- [`collect()`](../publisher/collect().md) — Collects all received elements, and emits a single array of the collection when the upstream publisher finishes.
- [`collect(_:)`](../publisher/collect(__)~20b6f2.md) — Collects up to the specified number of elements, and then emits a single array of the collection.
- [`collect(_:options:)`](../publisher/collect(__options_)~5ca492.md) — Collects elements by a given time-grouping strategy, and emits a single array of the collection.
- [`ignoreOutput()`](../publisher/ignoreoutput().md) — Ignores all upstream elements, but passes along the upstream publisher’s completion state (finished or failed).
- [`reduce(_:_:)`](../publisher/reduce(____)~6df4b1.md) — Applies a closure that collects each element of a stream and publishes a final result upon completion.
- [`tryReduce(_:_:)`](../publisher/tryreduce(____)~f11046.md) — Applies an error-throwing closure that collects each element of a stream and publishes a final result upon completion.
