---
title: "pixelFormatType"
path: /documentation/avfoundation/avsemanticsegmentationmatte/pixelformattype
url: https://developer.apple.com/documentation/avfoundation/avsemanticsegmentationmatte/pixelformattype
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# pixelFormatType

*Instance Property*

The pixel format type for this object’s internal matting image.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
var pixelFormatType: OSType { get }
```

## Discussion

Currently, the only supported pixel format type for the matting image is [`kCVPixelFormatType_OneComponent8`](../../corevideo/kcvpixelformattype_onecomponent8.md).

## See Also

### Inspecting a segmentation matte

- [`matteType`](mattetype-swift.property.md) — The semantic segmentation matte image type.
- [`AVSemanticSegmentationMatte.MatteType`](mattetype-swift.struct.md) — A structure that defines the types of segmentation matte images that you can capture along with the primary image.
- [`mattingImage`](mattingimage.md) — The semantic segmentation matte’s internal image.
