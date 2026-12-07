---
title: "setInvalidateHandler(_:)"
path: /documentation/coremedia/cmsamplebuffer/setinvalidatehandler(_:)
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/setinvalidatehandler(_:)
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# setInvalidateHandler(_:)

*Instance Method*

Sets a closure for the sample buffer to call when it’s invalidated.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func setInvalidateHandler(_ body: @escaping (CMSampleBuffer) throws -> Void) throws
```

## Parameters

- `body`: The invalidation handler.

## Discussion

A sample buffer can only have one invalidation handler.

## See Also

### Invalidating Sample Buffers

- [`isValid`](isvalid.md) — A Boolean value that indicates whether the sample buffer is valid.
- [`invalidate()`](invalidate().md) — Invalidates a sample buffer by calling its invalidation handler.
