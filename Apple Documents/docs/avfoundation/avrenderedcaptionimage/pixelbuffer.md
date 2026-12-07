---
title: "pixelBuffer"
path: /documentation/avfoundation/avrenderedcaptionimage/pixelbuffer
url: https://developer.apple.com/documentation/avfoundation/avrenderedcaptionimage/pixelbuffer
kind: property
module: AVFoundation
platforms: "iOS 18.0+ (deprecated 27.0), iPadOS 18.0+ (deprecated 27.0), Mac Catalyst 18.0+ (deprecated 27.0), macOS 15.0+ (deprecated 27.0)"
---

# pixelBuffer

*Instance Property*

An object that contains pixel data for the rendered caption.

**Availability:** iOS 18.0+ (deprecated 27.0), iPadOS 18.0+ (deprecated 27.0), Mac Catalyst 18.0+ (deprecated 27.0), macOS 15.0+ (deprecated 27.0)

```swift
var pixelBuffer: CVPixelBuffer { get }
```

## See Also

### Inspecting the image

- [`readOnlyPixelBuffer`](readonlypixelbuffer.md) — A CVReadOnlyPixelBuffer that contains pixel data for the rendered caption
- [`position`](position.md) — A point that defines the position, in pixels, of the rendered caption image relative to the video frame.
