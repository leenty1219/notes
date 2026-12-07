---
title: "init(format:)"
path: /documentation/avfoundation/avcapturephotosettings/init(format:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/init(format:)
kind: init
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# init(format:)

*Initializer*

Creates a photo settings object with the specified output format.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
convenience init(format: [String : Any]?)
```

## Parameters

- `format`: A dictionary of Core Video pixel buffer attributes or AVFoundation video settings constants (see Video Settings).

  To capture a photo in an uncompressed format, such as 420f, 420v, or BGRA, set the key [`kCVPixelBufferPixelFormatTypeKey`](../../corevideo/kcvpixelbufferpixelformattypekey.md) in the `format` dictionary. The corresponding value must be one of the pixel format identifiers listed in the [`availablePhotoPixelFormatTypes`](../avcapturephotooutput/availablephotopixelformattypes-6eyb.md) array of your photo capture output.

  To capture a photo in a compressed format, such as JPEG, set the key [`AVVideoCodecKey`](../avvideocodeckey.md) in the `format` dictionary. The corresponding value must be one of the codec identifiers listed in the [`availablePhotoCodecTypes`](../avcapturephotooutput/availablephotocodectypes.md) array of your photo capture output. For a compressed format, you can also specify a compression level with the key [`AVVideoQualityKey`](../avvideoqualitykey.md).

## Return Value

A new photo settings object.

## Mentioned in

- [Capturing uncompressed image data](../capturing-uncompressed-image-data.md)

## Discussion

Requesting capture in a processed format adds requirements for other photo settings: for details, see the [`format`](format.md) property. The capture output validates these requirements when you call the [`capturePhoto(with:delegate:)`](../avcapturephotooutput/capturephoto(with_delegate_)~bcf59a.md) method. If your settings and delegate don’t meet these requirements, that method raises an exception.

## See Also

### Creating photo settings

- [`init(rawPixelFormatType:)`](init(rawpixelformattype_)~ca095c.md) — Creates a photo settings object for RAW-format-only capture with the specified pixel format.
- [`init(rawPixelFormatType:processedFormat:)`](init(rawpixelformattype_processedformat_)~dbee00.md) — Creates a photo settings object for capture in both RAW format and a processed format.
- [`init(rawPixelFormatType:rawFileType:processedFormat:processedFileType:)`](init(rawpixelformattype_rawfiletype_processedformat_processedfiletype_)~e78c6a.md) — Creates a photo settings object for capture in both RAW format and a processed format with the specified output file types.
- [`init(from:)`](init(from_)~ac2c58.md) — Creates a unique photo settings object, copying all settings values from the specified photo settings object.
