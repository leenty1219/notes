---
title: "Publishers.PrefetchStrategy"
path: /documentation/combine/publishers/prefetchstrategy
url: https://developer.apple.com/documentation/combine/publishers/prefetchstrategy
kind: enum
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.PrefetchStrategy

*Enumeration*

A strategy for filling a buffer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum PrefetchStrategy
```

## Topics

### Prefetching strategies

- [`Publishers.PrefetchStrategy.byRequest`](prefetchstrategy/byrequest.md) — A strategy that avoids prefetching and instead performs requests on demand.
- [`Publishers.PrefetchStrategy.keepFull`](prefetchstrategy/keepfull.md) — A strategy to fill the buffer at subscription time, and keep it full thereafter.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.

## See Also

### Buffering elements

- [`buffer(size:prefetch:whenFull:)`](../publisher/buffer(size_prefetch_whenfull_)~8f20de.md) — Buffers elements received from an upstream publisher.
- [`Publishers.BufferingStrategy`](bufferingstrategy.md) — A strategy that handles exhaustion of a buffer’s capacity.
