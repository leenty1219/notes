---
title: "Publishers.PrefetchStrategy.byRequest"
path: /documentation/combine/publishers/prefetchstrategy/byrequest
url: https://developer.apple.com/documentation/combine/publishers/prefetchstrategy/byrequest
kind: case
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# Publishers.PrefetchStrategy.byRequest

*Case*

A strategy that avoids prefetching and instead performs requests on demand.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
case byRequest
```

## Discussion

This strategy just forwards the downstream’s requests to the upstream publisher.

## See Also

### Prefetching strategies

- [`Publishers.PrefetchStrategy.keepFull`](keepfull.md) — A strategy to fill the buffer at subscription time, and keep it full thereafter.
