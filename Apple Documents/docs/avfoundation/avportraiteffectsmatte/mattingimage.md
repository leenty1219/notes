---
title: "mattingImage"
path: /documentation/avfoundation/avportraiteffectsmatte/mattingimage
url: https://developer.apple.com/documentation/avfoundation/avportraiteffectsmatte/mattingimage
kind: property
module: AVFoundation
platforms: "iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+"
---

# mattingImage

*Instance Property*

The portrait effects matte’s internal image, formatted as a pixel buffer.

**Availability:** iOS 12.0+, iPadOS 12.0+, Mac Catalyst 14.0+, macOS 10.14+, tvOS 12.0+, visionOS 1.0+, watchOS 5.0+

```swift
var mattingImage: CVPixelBuffer { get }
```

## Discussion

Query the pixel format using the [`pixelFormatType`](pixelformattype.md) property.

## See Also

### Examining a Portrait Effects matte

- [Extracting Portrait Effects matte image data from a photo](../extracting-portrait-effects-matte-image-data-from-a-photo.md) — Check for portrait effects matte metadata in existing images.
- [`pixelFormatType`](pixelformattype.md) — The pixel format type of this portrait effects matte’s internal image.
- [`dictionaryRepresentation(forAuxiliaryDataType:)`](dictionaryrepresentation(forauxiliarydatatype_)~613e0a.md) — A dictionary of primitive map information used for writing an image file with a portrait effects matte.
