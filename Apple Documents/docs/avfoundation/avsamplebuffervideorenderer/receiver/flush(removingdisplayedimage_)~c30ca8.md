---
title: "flush(removingDisplayedImage:)"
path: /documentation/avfoundation/avsamplebuffervideorenderer/receiver/flush(removingdisplayedimage:)
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer/receiver/flush(removingdisplayedimage:)
kind: method
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# flush(removingDisplayedImage:)

*Instance Method*

Instructs the receiver to discard pending enqueued sample buffers and call the provided block when complete. This method suspends until the flush is complete.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
nonisolated(nonsending) func flush(removingDisplayedImage removeDisplayedImage: Bool) async
```

## Parameters

- `removeDisplayedImage`: Set to true to remove any currently displayed image, false to preserve any current image.

## Discussion

A flush resets decoder state. The next frame passed to enqueueSampleBuffer: should be an IDR frame (also known as a key frame or sync sample).

## See Also

### Flushing the receiver

- [`flush()`](flush().md) — Instructs the receiver to discard pending enqueued sample buffers.
