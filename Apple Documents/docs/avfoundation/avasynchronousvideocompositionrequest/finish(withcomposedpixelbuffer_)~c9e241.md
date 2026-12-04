---
title: "finish(withComposedPixelBuffer:)"
path: /documentation/avfoundation/avasynchronousvideocompositionrequest/finish(withcomposedpixelbuffer:)
url: https://developer.apple.com/documentation/avfoundation/avasynchronousvideocompositionrequest/finish(withcomposedpixelbuffer:)
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# finish(withComposedPixelBuffer:)

*Instance Method*

The method that the custom compositor calls when composition succeeds.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func finish(withComposedPixelBuffer readOnlyPixelBuffer: CVReadOnlyPixelBuffer)
```

## See Also

### Finishing the request

- [`finish(withComposedVideoFrame:)`](finish(withcomposedvideoframe_)~ea72de.md) — Finishes the request to compose the frame. *(deprecated)*
- [`finish(withComposedTaggedBuffers:)`](finish(withcomposedtaggedbuffers_)~eef6f6.md) — The method that the custom compositor calls when composition succeeds.
- [`finish(with:)`](finish(with_)~278a92.md) — Finishes the request with an error.
- [`finishCancelledRequest()`](finishcancelledrequest().md) — Cancels the request to compose a video frame.
