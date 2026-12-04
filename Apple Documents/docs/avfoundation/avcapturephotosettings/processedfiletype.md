---
title: "processedFileType"
path: /documentation/avfoundation/avcapturephotosettings/processedfiletype
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/processedfiletype
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# processedFileType

*Instance Property*

The container file format for eventual output of the processed image.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
var processedFileType: AVFileType? { get }
```

## Discussion

You specify a file format when creating capture settings with the [`init(rawPixelFormatType:rawFileType:processedFormat:processedFileType:)`](init(rawpixelformattype_rawfiletype_processedformat_processedfiletype_)~e78c6a.md) initializer. If you didn’t specify a file format, this value is `nil`, and the photo output automatically chooses a default file format appropriate to the [`format`](format.md) property.

## See Also

### Inspecting settings

- [`uniqueID`](uniqueid.md) — A unique identifier for this photo settings instance.
- [`format`](format.md) — A dictionary describing the processed format (for example, JPEG) to deliver captured photos in.
- [`rawFileType`](rawfiletype.md) — The container file format for eventual output of the RAW image.
- [`rawPhotoPixelFormatType`](rawphotopixelformattype.md) — An identifier for the Bayer RAW pixel format to deliver captured RAW photos in.
