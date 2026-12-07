---
title: "makeMutablePixelBuffer()"
path: /documentation/avfoundation/avvideocompositionrendercontext/makemutablepixelbuffer()
url: https://developer.apple.com/documentation/avfoundation/avvideocompositionrendercontext/makemutablepixelbuffer()
kind: method
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# makeMutablePixelBuffer()

*Instance Method*

Vends a CVMutablePixelBuffer to use for rendering. The buffer will have its kCVImageBufferCleanApertureKey and kCVImageBufferPixelAspectRatioKey attachments set to match the current composition processor properties.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
func makeMutablePixelBuffer() throws -> CVMutablePixelBuffer
```

## Return Value

A CVMutablePixelBuffer to use for rendering.

## Discussion

> **Throws**
>
> Insufficient memory or other system error.

## See Also

### Creating the pixel buffer

- [`newPixelBuffer()`](newpixelbuffer().md) — Returns a pixel buffer to use for rendering. *(deprecated)*
