---
title: "finish(withComposedVideoFrame:)"
path: /documentation/avfoundation/avasynchronousvideocompositionrequest/finish(withcomposedvideoframe:)
url: https://developer.apple.com/documentation/avfoundation/avasynchronousvideocompositionrequest/finish(withcomposedvideoframe:)
kind: method
module: AVFoundation
platforms: "iOS 7.0+ (deprecated 27.0), iPadOS 7.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.9+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# finish(withComposedVideoFrame:)

*Instance Method*

Finishes the request to compose the frame.

**Availability:** iOS 7.0+ (deprecated 27.0), iPadOS 7.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), macOS 10.9+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func finish(withComposedVideoFrame composedVideoFrame: CVPixelBuffer)
```

## Parameters

- `composedVideoFrame`: The successfully composed pixel buffer.

## Discussion

A custom compositor calls this method to indicate that it’s composed a frame successfully.

## See Also

### Finishing the request

- [`finish(withComposedPixelBuffer:)`](finish(withcomposedpixelbuffer_)~c9e241.md) — The method that the custom compositor calls when composition succeeds.
- [`finish(withComposedTaggedBuffers:)`](finish(withcomposedtaggedbuffers_)~eef6f6.md) — The method that the custom compositor calls when composition succeeds.
- [`finish(with:)`](finish(with_)~278a92.md) — Finishes the request with an error.
- [`finishCancelledRequest()`](finishcancelledrequest().md) — Cancels the request to compose a video frame.
