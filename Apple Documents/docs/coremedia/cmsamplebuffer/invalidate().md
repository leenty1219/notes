---
title: "invalidate()"
path: /documentation/coremedia/cmsamplebuffer/invalidate()
url: https://developer.apple.com/documentation/coremedia/cmsamplebuffer/invalidate()
kind: method
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# invalidate()

*Instance Method*

Invalidates a sample buffer by calling its invalidation handler.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func invalidate() throws
```

## Discussion

You can’t use a sample buffer after invalidating it; all of its accessors throw errors.

> **Important**
>
>  Don’t invalidate a sample buffer that another process is accessing concurrently.

## See Also

### Invalidating Sample Buffers

- [`isValid`](isvalid.md) — A Boolean value that indicates whether the sample buffer is valid.
- [`setInvalidateHandler(_:)`](setinvalidatehandler(__)~3f85b4.md) — Sets a closure for the sample buffer to call when it’s invalidated.
