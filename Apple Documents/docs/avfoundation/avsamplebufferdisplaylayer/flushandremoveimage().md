---
title: "flushAndRemoveImage()"
path: /documentation/avfoundation/avsamplebufferdisplaylayer/flushandremoveimage()
url: https://developer.apple.com/documentation/avfoundation/avsamplebufferdisplaylayer/flushandremoveimage()
kind: method
module: AVFoundation
platforms: "iOS 8.0+ (deprecated 18.0), iPadOS 8.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.8+ (deprecated 15.0), tvOS 10.2+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)"
---

# flushAndRemoveImage()

*Instance Method*

Instructs the layer to discard pending enqueued sample buffers and remove any currently displayed image.

**Availability:** iOS 8.0+ (deprecated 18.0), iPadOS 8.0+ (deprecated 18.0), Mac Catalyst 13.1+ (deprecated 18.0), macOS 10.8+ (deprecated 15.0), tvOS 10.2+ (deprecated 18.0), visionOS 1.0+ (deprecated 2.0)

```swift
func flushAndRemoveImage()
```

## Discussion

Apple discourages the use of this symbol in iOS 17, tvOS 17, and macOS 14 and later. Use [`flush(removingDisplayedImage:completionHandler:)`](../avsamplebuffervideorenderer/flush(removingdisplayedimage_completionhandler_)~a5a6ab.md) on the [`sampleBufferRenderer`](samplebufferrenderer.md) instead.

It is not possible to determine which sample buffers have been decoded, so the next frame passed to [`enqueue(_:)`](enqueue(__)~79b204.md) should be an IDR frame (also known as a key frame or sync sample).

## See Also

### Flushing sample buffers

- [`flush()`](flush().md) — Instructs the layer to discard any enqueued sample buffers that are pending. *(deprecated)*
