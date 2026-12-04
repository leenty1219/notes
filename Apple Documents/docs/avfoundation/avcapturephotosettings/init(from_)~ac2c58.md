---
title: "init(from:)"
path: /documentation/avfoundation/avcapturephotosettings/init(from:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/init(from:)
kind: init
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# init(from:)

*Initializer*

Creates a unique photo settings object, copying all settings values from the specified photo settings object.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
convenience init(from photoSettings: AVCapturePhotoSettings)
```

## Parameters

- `photoSettings`: The photo settings object from which to copy settings.

## Return Value

A new photo settings object.

## Discussion

It is illegal to reuse a [`AVCapturePhotoSettings`](../avcapturephotosettings.md) instance for multiple captures. Calling the [`capturePhoto(with:delegate:)`](../avcapturephotooutput/capturephoto(with_delegate_)~bcf59a.md) method throws an exception if the [`uniqueID`](uniqueid.md) value of the `settings` parameter matches that of any previously used settings object.

To reuse a specific combination of settings, use this initializer to create a new [`AVCapturePhotoSettings`](../avcapturephotosettings.md) instance from an existing photo settings object. The newly created instance has a new, unique value for its [`uniqueID`](uniqueid.md) property, but copies the values for all other properties from the `photoSettings` parameter.

## See Also

### Creating photo settings

- [`init(format:)`](init(format_)~a20a34.md) — Creates a photo settings object with the specified output format.
- [`init(rawPixelFormatType:)`](init(rawpixelformattype_)~ca095c.md) — Creates a photo settings object for RAW-format-only capture with the specified pixel format.
- [`init(rawPixelFormatType:processedFormat:)`](init(rawpixelformattype_processedformat_)~dbee00.md) — Creates a photo settings object for capture in both RAW format and a processed format.
- [`init(rawPixelFormatType:rawFileType:processedFormat:processedFileType:)`](init(rawpixelformattype_rawfiletype_processedformat_processedfiletype_)~e78c6a.md) — Creates a photo settings object for capture in both RAW format and a processed format with the specified output file types.
