---
title: "readOnlyPixelBuffer"
path: /documentation/avfoundation/avrenderedcaptionimage/readonlypixelbuffer
url: https://developer.apple.com/documentation/avfoundation/avrenderedcaptionimage/readonlypixelbuffer
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+"
---

# readOnlyPixelBuffer

*Instance Property*

A CVReadOnlyPixelBuffer that contains pixel data for the rendered caption

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+

```swift
var readOnlyPixelBuffer: CVReadOnlyPixelBuffer { get }
```

## Discussion

The pixel format is fixed to `kCVPixelFormatType_32BGRA` defined in <CoreVideo/CVPixelBuffer.h>

## See Also

### Inspecting the image

- [`pixelBuffer`](pixelbuffer.md) — An object that contains pixel data for the rendered caption. *(deprecated)*
- [`position`](position.md) — A point that defines the position, in pixels, of the rendered caption image relative to the video frame.
