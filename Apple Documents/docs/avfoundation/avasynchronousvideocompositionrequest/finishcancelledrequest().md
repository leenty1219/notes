---
title: "finishCancelledRequest()"
path: /documentation/avfoundation/avasynchronousvideocompositionrequest/finishcancelledrequest()
url: https://developer.apple.com/documentation/avfoundation/avasynchronousvideocompositionrequest/finishcancelledrequest()
kind: method
module: AVFoundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+"
---

# finishCancelledRequest()

*Instance Method*

Cancels the request to compose a video frame.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+

```swift
func finishCancelledRequest()
```

## See Also

### Finishing the request

- [`finish(withComposedVideoFrame:)`](finish(withcomposedvideoframe_)~ea72de.md) — Finishes the request to compose the frame. *(deprecated)*
- [`finish(withComposedPixelBuffer:)`](finish(withcomposedpixelbuffer_)~c9e241.md) — The method that the custom compositor calls when composition succeeds.
- [`finish(withComposedTaggedBuffers:)`](finish(withcomposedtaggedbuffers_)~eef6f6.md) — The method that the custom compositor calls when composition succeeds.
- [`finish(with:)`](finish(with_)~278a92.md) — Finishes the request with an error.
