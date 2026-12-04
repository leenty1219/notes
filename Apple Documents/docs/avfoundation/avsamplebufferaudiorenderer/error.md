---
title: "error"
path: /documentation/avfoundation/avsamplebufferaudiorenderer/error
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferaudiorenderer/error
kind: property
module: AVFoundation
platforms: "iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)"
---

# error

*Instance Property*

The error that caused the renderer to no longer render sample buffers.

**Availability:** iOS 11.0+ (deprecated 27.0), iPadOS 11.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.13+ (deprecated 27.0), tvOS 11.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 4.0+ (deprecated 27.0)

```swift
var error: (any Error)? { get }
```

## Discussion

The value of this property is nil unless the value of [`status`](status.md) is [`AVQueuedSampleBufferRenderingStatus.failed`](../avqueuedsamplebufferrenderingstatus/failed.md).
