---
title: "rawPhotoPixelFormatType"
path: /documentation/avfoundation/avcapturephotosettings/rawphotopixelformattype
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/rawphotopixelformattype
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# rawPhotoPixelFormatType

*Instance Property*

An identifier for the Bayer RAW pixel format to deliver captured RAW photos in.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var rawPhotoPixelFormatType: OSType { get }
```

## Discussion

This property is read-only—you specify a RAW pixel format when creating a settings object with the [`init(rawPixelFormatType:)`](init(rawpixelformattype_)~ca095c.md), [`init(rawPixelFormatType:processedFormat:)`](init(rawpixelformattype_processedformat_)~dbee00.md) initializer.

When capturing RAW images, the following requirements apply:

- The [`isAutoStillImageStabilizationEnabled`](isautostillimagestabilizationenabled.md) setting must be [`false`](../../swift/false.md).
- Your delegate object must implement the [`photoOutput(_:didFinishProcessingRawPhoto:previewPhoto:resolvedSettings:bracketSettings:error:)`](../avcapturephotocapturedelegate/photooutput(__didfinishprocessingrawphoto_previewphoto_resolvedsettings_bracketsettings_error_)~b2b2ae.md) method.
- The [`isHighResolutionPhotoEnabled`](ishighresolutionphotoenabled.md) setting may be [`true`](../../swift/true.md) or [`false`](../../swift/false.md), but that setting applies only to the separate processed image.

(You request separate processed images with the [`init(rawPixelFormatType:processedFormat:)`](init(rawpixelformattype_processedformat_)~dbee00.md) initializer. This restriction does not apply when you request RAW-only capture with the [`init(rawPixelFormatType:)`](init(rawpixelformattype_)~ca095c.md) initializer).

The capture output validates these requirements when you call the [`capturePhoto(with:delegate:)`](../avcapturephotooutput/capturephoto(with_delegate_)~bcf59a.md) method. If your settings and delegate do not meet these requirements, that method raises an exception.

## See Also

### Inspecting settings

- [`uniqueID`](uniqueid.md) — A unique identifier for this photo settings instance.
- [`format`](format.md) — A dictionary describing the processed format (for example, JPEG) to deliver captured photos in.
- [`processedFileType`](processedfiletype.md) — The container file format for eventual output of the processed image.
- [`rawFileType`](rawfiletype.md) — The container file format for eventual output of the RAW image.
