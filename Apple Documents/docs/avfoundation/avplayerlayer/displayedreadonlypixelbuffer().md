---
title: "displayedReadOnlyPixelBuffer()"
path: /documentation/avfoundation/avplayerlayer/displayedreadonlypixelbuffer()
url: https://developer.apple.com/documentation/avfoundation/avplayerlayer/displayedreadonlypixelbuffer()
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# displayedReadOnlyPixelBuffer()

*Instance Method*

Returns the pixel buffer which is currently being displayed.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func displayedReadOnlyPixelBuffer() -> CVReadOnlyPixelBuffer?
```

## Return Value

A CVReadOnlyPixelBuffer object.

## Discussion

CVReadOnlyPixelBuffer can be nil if the current player’s rate is non-zero, displayed pixel buffer is protected, no image is currently being displayed, or if the image is unavailable.

## See Also

### Processing pixel buffers

- [`pixelBufferAttributes`](pixelbufferattributes.md) — The attributes of the visual output that displays in the player layer during playback.
- [`displayedPixelBuffer()`](displayedpixelbuffer().md) — Returns the pixel buffer that the player layer currently displays. *(deprecated)*
