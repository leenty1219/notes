---
title: "collect(_:options:)"
path: /documentation/combine/publisher/collect(_:options:)
url: https://developer.apple.com/documentation/combine/publisher/collect(_:options:)
kind: method
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# collect(_:options:)

*Instance Method*

Collects elements by a given time-grouping strategy, and emits a single array of the collection.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func collect<S>(_ strategy: Publishers.TimeGroupingStrategy<S>, options: S.SchedulerOptions? = nil) -> Publishers.CollectByTime<Self, S> where S : Scheduler
```

## Parameters

- `strategy`: The timing group strategy used by the operator to collect and publish elements.
- `options`: Scheduler options to use for the strategy.

## Return Value

A publisher that collects elements by a given strategy, and emits a single array of the collection.

## Mentioned in

- [Processing Published Elements with Subscribers](../processing-published-elements-with-subscribers.md)

## Discussion

Use [`collect(_:options:)`](collect(__options_)~5ca492.md) to emit arrays of elements on a schedule specified by a [`Scheduler`](../scheduler.md) and `Stride` that you provide. At the end of each scheduled interval, the publisher sends an array that contains the items it collected. If the upstream publisher finishes before filling the buffer, the publisher sends an array that contains items it received. This may be fewer than the number of elements specified in the requested `Stride`.

If the upstream publisher fails with an error, this publisher forwards the error to the downstream receiver instead of sending its output.

The example above collects timestamps generated on a one-second [`Timer`](../../foundation/timer.md) in groups (`Stride`) of five.

```swift
let sub = Timer.publish(every: 1, on: .main, in: .default)
    .autoconnect()
    .collect(.byTime(RunLoop.main, .seconds(5)))
    .sink { print("\($0)", terminator: "\n\n") }

// Prints: "[2020-01-24 00:54:46 +0000, 2020-01-24 00:54:47 +0000,
//          2020-01-24 00:54:48 +0000, 2020-01-24 00:54:49 +0000,
//          2020-01-24 00:54:50 +0000]"
```

> **Note**
>
> When this publisher receives a request for `.max(n)` elements, it requests `.max(count * n)` from the upstream publisher.

## See Also

### Reducing elements

- [`collect()`](collect().md) — Collects all received elements, and emits a single array of the collection when the upstream publisher finishes.
- [`collect(_:)`](collect(__)~20b6f2.md) — Collects up to the specified number of elements, and then emits a single array of the collection.
- [`Publishers.TimeGroupingStrategy`](../publishers/timegroupingstrategy.md) — A strategy for collecting received elements.
- [`ignoreOutput()`](ignoreoutput().md) — Ignores all upstream elements, but passes along the upstream publisher’s completion state (finished or failed).
- [`reduce(_:_:)`](reduce(____)~6df4b1.md) — Applies a closure that collects each element of a stream and publishes a final result upon completion.
- [`tryReduce(_:_:)`](tryreduce(____)~f11046.md) — Applies an error-throwing closure that collects each element of a stream and publishes a final result upon completion.
