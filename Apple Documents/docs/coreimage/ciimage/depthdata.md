---
title: "depthData"
path: /documentation/coreimage/ciimage/depthdata
url: https://developer.apple.com/documentation/coreimage/ciimage/depthdata
kind: property
module: Core Image
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+"
---

# depthData

*Instance Property*

Depth data associated with the image.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+

```swift
var depthData: AVDepthData? { get }
```

## Discussion

Returns an [`AVDepthData`](../../avfoundation/avdepthdata.md) if the [`CIImage`](../ciimage.md) was created with [`imageWithData:`](imagewithdata_~a17d85.md) or [`imageWithContentsOfURL:`](imagewithcontentsofurl_~979f79.md) and one of the options [`auxiliaryDepth`](../ciimageoption/auxiliarydepth.md) or [`auxiliaryDisparity`](../ciimageoption/auxiliarydisparity.md), otherwise [`nil`](../../objectivec/nil-227m0.md).

## See Also

### Accessing Original Image Content

- [`cgImage`](cgimage.md) — The CoreGraphics image object this image was created from, if applicable.
- [`pixelBuffer`](pixelbuffer.md) — The CoreVideo pixel buffer this image was created from, if applicable.
- [`portraitEffectsMatte`](portraiteffectsmatte.md) — The portrait effects matte associated with the image.
- [`semanticSegmentationMatte`](semanticsegmentationmatte.md)
