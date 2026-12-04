---
title: "recommendedPixelBufferAttributes"
path: /documentation/avfoundation/avsamplebuffervideorenderer/recommendedpixelbufferattributes-6zrqb
url: https://developer.apple.com/documentation/avfoundation/avsamplebuffervideorenderer/recommendedpixelbufferattributes-6zrqb
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 17.4+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+"
---

# recommendedPixelBufferAttributes

*Instance Property*

Recommended pixel buffer attributes for optimal performance when using CMSampleBuffers containing CVPixelbuffers.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 17.4+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+

```swift
var recommendedPixelBufferAttributes: CVPixelBufferAttributes { get }
```

## Discussion

The returned attributes are not sufficient for pixel buffer creation. Use `CVPixelBufferAttributes/init?(merging:)` to merge these with other required attributes.

## See Also

### Accessing the pixel buffer

- [`displayedPixelBuffer()`](displayedpixelbuffer().md)
