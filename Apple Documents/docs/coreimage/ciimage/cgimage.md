---
title: "cgImage"
path: /documentation/coreimage/ciimage/cgimage
url: https://developer.apple.com/documentation/coreimage/ciimage/cgimage
kind: property
module: Core Image
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+"
---

# cgImage

*Instance Property*

The CoreGraphics image object this image was created from, if applicable.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+

```swift
var cgImage: CGImage? { get }
```

## Discussion

If this image was created using the [`init(cgImage:)`](init(cgimage_)-2kvvb~2fb332.md) or [`init(contentsOf:)`](init(contentsof_)~d53f41.md) initializer, this property’s value is the [`CGImage`](../../coregraphics/cgimage.md) object that provides the image’s underlying image data. Otherwise, this property’s value is `nil`—in this case you can obtain a CoreGraphics image by rendering the image with the [`CIContext`](../cicontext.md) [`createCGImage(_:from:)`](../cicontext/createcgimage(__from_)~39c198.md) method.

## See Also

### Accessing Original Image Content

- [`pixelBuffer`](pixelbuffer.md) — The CoreVideo pixel buffer this image was created from, if applicable.
- [`depthData`](depthdata.md) — Depth data associated with the image.
- [`portraitEffectsMatte`](portraiteffectsmatte.md) — The portrait effects matte associated with the image.
- [`semanticSegmentationMatte`](semanticsegmentationmatte.md)
