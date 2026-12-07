---
title: "portraitEffectsMatte"
path: /documentation/coreimage/ciimage/portraiteffectsmatte
url: https://developer.apple.com/documentation/coreimage/ciimage/portraiteffectsmatte
kind: property
module: Core Image
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+"
---

# portraitEffectsMatte

*Instance Property*

The portrait effects matte associated with the image.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 13.1+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+

```swift
var portraitEffectsMatte: AVPortraitEffectsMatte? { get }
```

## Discussion

[`AVPortraitEffectsMatte`](../../avfoundation/avportraiteffectsmatte.md) representation of portrait effects.

## See Also

### Accessing Original Image Content

- [`cgImage`](cgimage.md) — The CoreGraphics image object this image was created from, if applicable.
- [`pixelBuffer`](pixelbuffer.md) — The CoreVideo pixel buffer this image was created from, if applicable.
- [`depthData`](depthdata.md) — Depth data associated with the image.
- [`semanticSegmentationMatte`](semanticsegmentationmatte.md)
