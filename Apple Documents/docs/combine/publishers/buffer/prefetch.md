---
title: "prefetch"
path: /documentation/combine/publishers/buffer/prefetch
url: https://developer.apple.com/documentation/combine/publishers/buffer/prefetch
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# prefetch

*Instance Property*

The strategy for initially populating the buffer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let prefetch: Publishers.PrefetchStrategy
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
- [`size`](size.md) — The maximum number of elements to store.
- [`whenFull`](whenfull.md) — The action to take when the buffer becomes full.
