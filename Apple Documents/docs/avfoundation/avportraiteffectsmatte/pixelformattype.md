---
title: "pixelFormatType"
path: /documentation/avfoundation/avportraiteffectsmatte/pixelformattype
url: https://developer.apple.com/documentation/avfoundation/avportraiteffectsmatte/pixelformattype
kind: property
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# pixelFormatType

*Instance Property*

The pixel format type of this portrait effects matte’s internal image.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
var pixelFormatType: OSType { get }
```

## Discussion

The only supported pixel format type for the matting image is [`kCVPixelFormatType_OneComponent8`](../../corevideo/kcvpixelformattype_onecomponent8.md).

## See Also

### Examining a Portrait Effects matte

- [Extracting Portrait Effects matte image data from a photo](../extracting-portrait-effects-matte-image-data-from-a-photo.md) — Check for portrait effects matte metadata in existing images.
- [`mattingImage`](mattingimage.md) — The portrait effects matte’s internal image, formatted as a pixel buffer.
- [`dictionaryRepresentation(forAuxiliaryDataType:)`](dictionaryrepresentation(forauxiliarydatatype_)~613e0a.md) — A dictionary of primitive map information used for writing an image file with a portrait effects matte.
