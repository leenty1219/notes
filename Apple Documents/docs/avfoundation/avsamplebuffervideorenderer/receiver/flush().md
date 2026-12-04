---
title: "flush()"
path: /documentation/avfoundation/avsamplebuffervideorenderer/receiver/flush()
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer/receiver/flush()
kind: method
module: AVFoundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+"
---

# flush()

*Instance Method*

Instructs the receiver to discard pending enqueued sample buffers.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+

```swift
func flush()
```

## Discussion

Additional sample buffers can be appended after `flush()`.

> **Note**
>
> For video, it is not possible to determine which sample buffers have been decoded, so the next frame passed to enqueueSampleBuffer: should be an IDR frame (also known as a key frame or sync sample).

## See Also

### Flushing the receiver

- [`flush(removingDisplayedImage:)`](flush(removingdisplayedimage_)~c30ca8.md) — Instructs the receiver to discard pending enqueued sample buffers and call the provided block when complete. This method suspends until the flush is complete.
