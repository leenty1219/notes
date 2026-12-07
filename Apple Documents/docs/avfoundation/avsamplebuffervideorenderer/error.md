---
title: "error"
path: /documentation/avfoundation/avsamplebuffervideorenderer/error
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer/error
kind: property
module: AVFoundation
platforms: "iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), tvOS 17.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# error

*Instance Property*

An object the describes the error that caused the rendering failure.

**Availability:** iOS 17.0+ (deprecated 27.0), iPadOS 17.0+ (deprecated 27.0), Mac Catalyst 17.0+ (deprecated 27.0), macOS 14.0+ (deprecated 27.0), tvOS 17.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
var error: (any Error)? { get }
```

## Discussion

This value is `nil` by default. It only contains a valid error object when the [`status`](status.md) value is [`AVQueuedSampleBufferRenderingStatus.failed`](../avqueuedsamplebufferrenderingstatus/failed.md).

## See Also

### Inspecting the status

- [`status`](status.md) — A status value that indicates whether this object can enqueue and render sample buffers. *(deprecated)*
