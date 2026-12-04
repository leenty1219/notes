---
title: "finish(withComposedTaggedBuffers:)"
path: /documentation/avfoundation/avasynchronousvideocompositionrequest/finish(withcomposedtaggedbuffers:)
url: https://developer.apple.com/documentation/avfoundation/avasynchronousvideocompositionrequest/finish(withcomposedtaggedbuffers:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# finish(withComposedTaggedBuffers:)

*Instance Method*

The method that the custom compositor calls when composition succeeds.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func finish(withComposedTaggedBuffers taggedBuffers: [CMTaggedDynamicBuffer])
```

## Parameters

- `taggedBuffers`: The tagged buffers containing the composed tagged buffers. The tagged buffers must be compatible with the outputBufferDescription specified in the video composition. The outputBufferDescription must not be nil when calling this function. NOTE: If `AVVideoComposition/spatialConfigurations` is not empty, then `attach(spatialVideoConfiguration:to:)` must be called with one of the spatial configurations. An exception will be thrown otherwise. Also, all pixel buffers must be associated with the same spatial configuration. An exception will be thrown otherwise.

## See Also

### Finishing the request

- [`finish(withComposedVideoFrame:)`](finish(withcomposedvideoframe_)~ea72de.md) — Finishes the request to compose the frame. *(deprecated)*
- [`finish(withComposedPixelBuffer:)`](finish(withcomposedpixelbuffer_)~c9e241.md) — The method that the custom compositor calls when composition succeeds.
- [`finish(with:)`](finish(with_)~278a92.md) — Finishes the request with an error.
- [`finishCancelledRequest()`](finishcancelledrequest().md) — Cancels the request to compose a video frame.
