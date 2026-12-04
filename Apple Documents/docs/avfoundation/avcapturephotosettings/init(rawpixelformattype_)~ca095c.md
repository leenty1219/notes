---
title: "init(rawPixelFormatType:)"
path: /documentation/avfoundation/avcapturephotosettings/init(rawpixelformattype:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/init(rawpixelformattype:)
kind: init
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# init(rawPixelFormatType:)

*Initializer*

Creates a photo settings object for RAW-format-only capture with the specified pixel format.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
convenience init(rawPixelFormatType: OSType)
```

## Parameters

- `rawPixelFormatType`: The Bayer RAW pixel format type to use for capture. This value must be one of the format identifiers listed in the [`availableRawPhotoPixelFormatTypes`](../avcapturephotooutput/availablerawphotopixelformattypes-5fatm.md) array of your photo capture output.

## Return Value

A new photo settings object.

## Discussion

Use this initializer for RAW-only capture. To capture an image in both RAW format and a processed format (such as JPEG), use the [`init(rawPixelFormatType:processedFormat:)`](init(rawpixelformattype_processedformat_)~dbee00.md) initializer instead.

Requesting RAW format capture adds requirements for other photo settings: for details, see the [`rawPhotoPixelFormatType`](rawphotopixelformattype.md) property. The capture output validates these requirements when you call the [`capturePhoto(with:delegate:)`](../avcapturephotooutput/capturephoto(with_delegate_)~bcf59a.md) method. If your settings and delegate don’t meet these requirements, that method raises an exception.

## See Also

### Creating photo settings

- [`init(format:)`](init(format_)~a20a34.md) — Creates a photo settings object with the specified output format.
- [`init(rawPixelFormatType:processedFormat:)`](init(rawpixelformattype_processedformat_)~dbee00.md) — Creates a photo settings object for capture in both RAW format and a processed format.
- [`init(rawPixelFormatType:rawFileType:processedFormat:processedFileType:)`](init(rawpixelformattype_rawfiletype_processedformat_processedfiletype_)~e78c6a.md) — Creates a photo settings object for capture in both RAW format and a processed format with the specified output file types.
- [`init(from:)`](init(from_)~ac2c58.md) — Creates a unique photo settings object, copying all settings values from the specified photo settings object.
