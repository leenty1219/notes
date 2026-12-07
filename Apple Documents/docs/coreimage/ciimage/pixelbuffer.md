---
title: "pixelBuffer"
path: /documentation/coreimage/ciimage/pixelbuffer
url: https://developer.apple.com/documentation/coreimage/ciimage/pixelbuffer
kind: property
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# pixelBuffer

*Instance Property*

The CoreVideo pixel buffer this image was created from, if applicable.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
var pixelBuffer: CVPixelBuffer? { get }
```

## Discussion

If this image was create using the [`init(cvPixelBuffer:)`](init(cvpixelbuffer_)-3wng7~c52dc0.md) initializer, this property’s value is the [`CVPixelBuffer`](../../corevideo/cvpixelbuffer.md) object that provides the image’s underlying image data. Do not modify the contents of this pixel buffer; doing so will cause undefined rendering results.

Otherwise, this property’s value is `nil`—in this case you can obtain a pixel buffer by rendering the image with the [`CIContext`](../cicontext.md) [`render(_:to:)`](../cicontext/render(__to_)~d42def.md) method.

## See Also

### Accessing Original Image Content

- [`cgImage`](cgimage.md) — The CoreGraphics image object this image was created from, if applicable.
- [`depthData`](depthdata.md) — Depth data associated with the image.
- [`portraitEffectsMatte`](portraiteffectsmatte.md) — The portrait effects matte associated with the image.
- [`semanticSegmentationMatte`](semanticsegmentationmatte.md)
