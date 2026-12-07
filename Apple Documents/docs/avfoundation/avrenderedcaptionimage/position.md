---
title: "position"
path: /documentation/avfoundation/avrenderedcaptionimage/position
url: https://developer.apple.com/documentation/avfoundation/avrenderedcaptionimage/position
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+"
---

# position

*Instance Property*

A point that defines the position, in pixels, of the rendered caption image relative to the video frame.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+

```swift
var position: CGPoint { get }
```

## See Also

### Inspecting the image

- [`pixelBuffer`](pixelbuffer.md) — An object that contains pixel data for the rendered caption. *(deprecated)*
- [`readOnlyPixelBuffer`](readonlypixelbuffer.md) — A CVReadOnlyPixelBuffer that contains pixel data for the rendered caption
