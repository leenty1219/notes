---
title: "Publishers.PrefixUntilOutput"
path: /documentation/combine/publishers/prefixuntiloutput
url: https://developer.apple.com/documentation/combine/publishers/prefixuntiloutput
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.PrefixUntilOutput

*Structure*

A publisher that republishes elements until another publisher emits an element.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct PrefixUntilOutput<Upstream, Other> where Upstream : Publisher, Other : Publisher
```

## Topics

### Creating a prefix until output publisher

- [`init(upstream:other:)`](prefixuntiloutput/init(upstream_other_)~309c7e.md) — Creates a publisher that republishes elements until another publisher emits an element.

### Declaring supporting types

- [`Publishers.PrefixUntilOutput.Output`](prefixuntiloutput/output.md) — The kind of values published by this publisher.
- [`Publishers.PrefixUntilOutput.Failure`](prefixuntiloutput/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](prefixuntiloutput/upstream.md) — The publisher from which this publisher receives elements.
- [`other`](prefixuntiloutput/other.md) — Another publisher, whose first output causes this publisher to finish.

## Relationships

### Conforms To

- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Applying sequence operations to elements

- [`Publishers.DropUntilOutput`](dropuntiloutput.md) — A publisher that ignores elements from the upstream publisher until it receives an element from second publisher.
- [`Publishers.Drop`](drop.md) — A publisher that omits a specified number of elements before republishing later elements.
- [`Publishers.DropWhile`](dropwhile.md) — A publisher that omits elements from an upstream publisher until a given closure returns false.
- [`Publishers.TryDropWhile`](trydropwhile.md) — A publisher that omits elements from an upstream publisher until a given error-throwing closure returns false.
- [`Publishers.Concatenate`](concatenate.md) — A publisher that emits all of one publisher’s elements before those from another publisher.
- [`Publishers.PrefixWhile`](prefixwhile.md) — A publisher that republishes elements while a predicate closure indicates publishing should continue.
- [`Publishers.TryPrefixWhile`](tryprefixwhile.md) — A publisher that republishes elements while an error-throwing predicate closure indicates publishing should continue.
