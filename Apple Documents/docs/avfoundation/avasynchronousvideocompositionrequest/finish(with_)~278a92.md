---
title: "finish(with:)"
path: /documentation/avfoundation/avasynchronousvideocompositionrequest/finish(with:)
url: https://developer.apple.com/documentation/avfoundation/avasynchronousvideocompositionrequest/finish(with:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# finish(with:)

*Instance Method*

Finishes the request with an error.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
func finish(with error: any Error)
```

## Parameters

- `error`: Returns the error encountered during the compositing.

## Discussion

A custom compositor calls this method to indicate that the attempt to compose a frame failed.

## See Also

### Finishing the request

- [`finish(withComposedVideoFrame:)`](finish(withcomposedvideoframe_)~ea72de.md) — Finishes the request to compose the frame. *(deprecated)*
- [`finish(withComposedPixelBuffer:)`](finish(withcomposedpixelbuffer_)~c9e241.md) — The method that the custom compositor calls when composition succeeds.
- [`finish(withComposedTaggedBuffers:)`](finish(withcomposedtaggedbuffers_)~eef6f6.md) — The method that the custom compositor calls when composition succeeds.
- [`finishCancelledRequest()`](finishcancelledrequest().md) — Cancels the request to compose a video frame.
