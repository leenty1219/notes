---
title: "photoSettings"
path: /documentation/avfoundation/avcapturephotosettings/photosettings
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/photosettings
kind: method
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# photoSettings

*Type Method*

Creates a photo settings object with default settings.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```occ
+ (instancetype) photoSettings;
```

## Return Value

A new photo settings object.

## Discussion

Capturing a photo with default settings delivers a single image in JPEG format.

Requesting capture in a processed format (such as JPEG) adds requirements for other photo settings: for details, see the [`format`](format.md) property. The capture output validates these requirement when you call the [`capturePhoto(with:delegate:)`](../avcapturephotooutput/capturephoto(with_delegate_)~bcf59a.md) method. If your settings and delegate don’t meet these requirement, that method raises an exception.

## See Also

### Creating photo settings

- [`init(format:)`](init(format_)~a20a34.md) — Creates a photo settings object with the specified output format.
- [`init(rawPixelFormatType:)`](init(rawpixelformattype_)~ca095c.md) — Creates a photo settings object for RAW-format-only capture with the specified pixel format.
- [`init(rawPixelFormatType:processedFormat:)`](init(rawpixelformattype_processedformat_)~dbee00.md) — Creates a photo settings object for capture in both RAW format and a processed format.
- [`init(rawPixelFormatType:rawFileType:processedFormat:processedFileType:)`](init(rawpixelformattype_rawfiletype_processedformat_processedfiletype_)~e78c6a.md) — Creates a photo settings object for capture in both RAW format and a processed format with the specified output file types.
- [`init(from:)`](init(from_)~ac2c58.md) — Creates a unique photo settings object, copying all settings values from the specified photo settings object.
