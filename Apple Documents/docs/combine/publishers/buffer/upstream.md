---
title: "upstream"
path: /documentation/combine/publishers/buffer/upstream
url: https://developer.apple.com/documentation/combine/publishers/buffer/upstream
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# upstream

*Instance Property*

The publisher from which this publisher receives elements.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let upstream: Upstream
```

## See Also

### Inspecting publisher properties

- [`size`](size.md) — The maximum number of elements to store.
- [`prefetch`](prefetch.md) — The strategy for initially populating the buffer.
- [`whenFull`](whenfull.md) — The action to take when the buffer becomes full.
