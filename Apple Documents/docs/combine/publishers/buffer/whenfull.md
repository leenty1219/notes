---
title: "whenFull"
path: /documentation/combine/publishers/buffer/whenfull
url: https://developer.apple.com/documentation/combine/publishers/buffer/whenfull
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# whenFull

*Instance Property*

The action to take when the buffer becomes full.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let whenFull: Publishers.BufferingStrategy<Publishers.Buffer<Upstream>.Failure>
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
- [`size`](size.md) — The maximum number of elements to store.
- [`prefetch`](prefetch.md) — The strategy for initially populating the buffer.
