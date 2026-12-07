---
title: "Publishers.Scan"
path: /documentation/combine/publishers/scan
url: https://developer.apple.com/documentation/combine/publishers/scan
kind: struct
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.Scan

*Structure*

A publisher that transforms elements from the upstream publisher by providing the current element to a closure along with the last value returned by the closure.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
struct Scan<Upstream, Output> where Upstream : Publisher
```

## Topics

### Creating a scan publisher

- [`init(upstream:initialResult:nextPartialResult:)`](scan/init(upstream_initialresult_nextpartialresult_)~cb3dcf.md) — Creates a publisher that transforms elements from the upstream publisher by providing the current element to a closure along with the last value returned by the closure.

### Declaring supporting types

- [`Publishers.Output`](output.md) — A publisher that publishes elements specified by a range in the sequence of published elements.
- [`Publishers.Scan.Failure`](scan/failure.md) — The kind of errors this publisher might publish.

### Inspecting publisher properties

- [`upstream`](scan/upstream.md) — The publisher that this publisher receives elements from.
- [`initialResult`](scan/initialresult.md) — The previous result returned by the `nextPartialResult` closure.
- [`nextPartialResult`](scan/nextpartialresult.md) — An error-throwing closure that takes as its arguments the previous value returned by the closure and the next element emitted from the upstream publisher.

## Relationships

### Conforms To

- [`Publisher`](../publisher.md) — Declares that a type can transmit a sequence of values over time.

## See Also

### Mapping elements

- [`Publishers.Map`](map.md) — A publisher that transforms all elements from the upstream publisher with a provided closure.
- [`Publishers.TryMap`](trymap.md) — A publisher that transforms all elements from the upstream publisher with a provided error-throwing closure.
- [`Publishers.MapError`](maperror.md) — A publisher that converts any failure from the upstream publisher into a new error.
- [`Publishers.TryScan`](tryscan.md) — A publisher that transforms elements from the upstream publisher by providing the current element to a failable closure along with the last value returned by the closure.
- [`Publishers.SetFailureType`](setfailuretype.md) — A publisher that appears to send a specified failure type.
