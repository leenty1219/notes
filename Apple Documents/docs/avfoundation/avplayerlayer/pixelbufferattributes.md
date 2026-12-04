---
title: "pixelBufferAttributes"
path: /documentation/avfoundation/avplayerlayer/pixelbufferattributes
url: https://developer.apple.com/documentation/avfoundation/avplayerlayer/pixelbufferattributes
kind: property
module: AVFoundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+"
---

# pixelBufferAttributes

*Instance Property*

The attributes of the visual output that displays in the player layer during playback.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+

```swift
var pixelBufferAttributes: [String : Any]? { get set }
```

## Discussion

Use this property to customize the format of the pixel buffers that the player layer vends.

## See Also

### Processing pixel buffers

- [`displayedPixelBuffer()`](displayedpixelbuffer().md) — Returns the pixel buffer that the player layer currently displays. *(deprecated)*
- [`displayedReadOnlyPixelBuffer()`](displayedreadonlypixelbuffer().md) — Returns the pixel buffer which is currently being displayed.
