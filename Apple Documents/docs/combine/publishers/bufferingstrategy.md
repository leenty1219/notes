---
title: "Publishers.BufferingStrategy"
path: /documentation/combine/publishers/bufferingstrategy
url: https://developer.apple.com/documentation/combine/publishers/bufferingstrategy
kind: enum
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.BufferingStrategy

*Enumeration*

A strategy that handles exhaustion of a buffer’s capacity.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum BufferingStrategy<Failure> where Failure : Error
```

## Topics

### Buffering strategies

- [`Publishers.BufferingStrategy.dropNewest`](bufferingstrategy/dropnewest.md) — When the buffer is full, discard the newly received element.
- [`Publishers.BufferingStrategy.dropOldest`](bufferingstrategy/dropoldest.md) — When the buffer is full, discard the oldest element in the buffer.
- [`Publishers.BufferingStrategy.customError(_:)`](bufferingstrategy/customerror(__)~95bb24.md) — When the buffer is full, execute the closure to provide a custom error.

## See Also

### Buffering elements

- [`buffer(size:prefetch:whenFull:)`](../publisher/buffer(size_prefetch_whenfull_)~8f20de.md) — Buffers elements received from an upstream publisher.
- [`Publishers.PrefetchStrategy`](prefetchstrategy.md) — A strategy for filling a buffer.
