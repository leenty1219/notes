---
title: "Publishers.TryAllSatisfy"
path: /documentation/combine/publishers/tryallsatisfy
url: https://developer.apple.com/documentation/combine/publishers/tryallsatisfy
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.TryAllSatisfy

*Structure*

A publisher that publishes a single Boolean value that indicates whether all received elements pass a given error-throwing predicate.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct TryAllSatisfy<Upstream> where Upstream : Publisher
```

## Topics

### Creating a try-all-satisfy publisher

- [`init(upstream:predicate:)`](tryallsatisfy/init(upstream_predicate_)~b15b6d.md) — Returns a publisher that publishes a single Boolean value that indicates whether all received elements pass a given error-throwing predicate.

### Declaring supporting types

- [`Publishers.TryAllSatisfy.Output`](tryallsatisfy/output.md) — The kind of values published by this publisher.
- [`Publishers.TryAllSatisfy.Failure`](tryallsatisfy/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](tryallsatisfy/upstream.md) — The publisher from which this publisher receives elements.
- [`predicate`](tryallsatisfy/predicate.md) — A closure that evaluates each received element.

## Relationships

### Conforms To

- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Applying matching criteria to elements

- [`Publishers.Contains`](contains.md) — A publisher that emits a Boolean value when it receives a specific element from its upstream publisher.
- [`Publishers.ContainsWhere`](containswhere.md) — A publisher that emits a Boolean value upon receiving an element that satisfies the predicate closure.
- [`Publishers.TryContainsWhere`](trycontainswhere.md) — A publisher that emits a Boolean value upon receiving an element that satisfies the throwing predicate closure.
- [`Publishers.AllSatisfy`](allsatisfy.md) — A publisher that publishes a single Boolean value that indicates whether all received elements pass a given predicate.
