---
title: "displayedPixelBuffer()"
path: /documentation/avfoundation/avplayerlayer/displayedpixelbuffer()
url: https://developer.apple.com/documentation/avfoundation/avplayerlayer/displayedpixelbuffer()
kind: method
module: AVFoundation
platforms: "iOS 16.0+ (deprecated 27.0), iPadOS 16.0+ (deprecated 27.0), Mac Catalyst 16.0+ (deprecated 27.0), macOS 13.0+ (deprecated 27.0), tvOS 16.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)"
---

# displayedPixelBuffer()

*Instance Method*

Returns the pixel buffer that the player layer currently displays.

**Availability:** iOS 16.0+ (deprecated 27.0), iPadOS 16.0+ (deprecated 27.0), Mac Catalyst 16.0+ (deprecated 27.0), macOS 13.0+ (deprecated 27.0), tvOS 16.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0)

```swift
func displayedPixelBuffer() -> CVPixelBuffer?
```

## Return Value

The currently displayed pixel buffer, or `nil` if one isn’t available.

## Discussion

This method only returns an image when playback is in a paused state, and otherwise returns `nil`. It also returns `nil` when displaying protected content or if the layer isn’t currently displaying an image.

## See Also

### Processing pixel buffers

- [`pixelBufferAttributes`](pixelbufferattributes.md) — The attributes of the visual output that displays in the player layer during playback.
- [`displayedReadOnlyPixelBuffer()`](displayedreadonlypixelbuffer().md) — Returns the pixel buffer which is currently being displayed.
