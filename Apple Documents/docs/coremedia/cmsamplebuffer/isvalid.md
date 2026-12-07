---
title: "isValid"
path: /documentation/coremedia/cmsamplebuffer/isvalid
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/isvalid
kind: property
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# isValid

*Instance Property*

A Boolean value that indicates whether the sample buffer is valid.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var isValid: Bool { get }
```

## See Also

### Invalidating Sample Buffers

- [`setInvalidateHandler(_:)`](setinvalidatehandler(__)~3f85b4.md) — Sets a closure for the sample buffer to call when it’s invalidated.
- [`invalidate()`](invalidate().md) — Invalidates a sample buffer by calling its invalidation handler.
