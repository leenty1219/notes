---
title: "size"
path: /documentation/combine/publishers/buffer/size
url: https://developer.apple.com/documentation/combine/publishers/buffer/size
kind: property
module: Combine
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# size

*Instance Property*

The maximum number of elements to store.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
let size: Int
```

## See Also

### Inspecting publisher properties

- [`upstream`](upstream.md) — The publisher from which this publisher receives elements.
- [`prefetch`](prefetch.md) — The strategy for initially populating the buffer.
- [`whenFull`](whenfull.md) — The action to take when the buffer becomes full.
