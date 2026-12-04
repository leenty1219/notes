---
title: "availableRawPhotoPixelFormatTypes"
path: /documentation/avfoundation/avcapturephotooutput/availablerawphotopixelformattypes-5fatm
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/availablerawphotopixelformattypes-5fatm
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# availableRawPhotoPixelFormatTypes

*Instance Property*

The pixel formats the capture output supports for RAW photo capture.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```occ
@property (nonatomic, readonly) NSArray<NSNumber *> * availableRawPhotoPixelFormatTypes;
```

## Mentioned in

- [Capturing photos in RAW and Apple ProRAW formats](../capturing-photos-in-raw-and-apple-proraw-formats.md)

## Discussion

To capture a photo in RAW format, use the [`init(rawPixelFormatType:)`](../avcapturephotosettings/init(rawpixelformattype_)~ca095c.md) or [`init(rawPixelFormatType:processedFormat:)`](../avcapturephotosettings/init(rawpixelformattype_processedformat_)~dbee00.md) initializer to create your photo settings object. The value for that initializer’s `rawPixelFormatType` parameter must be one of the Bayer RAW format identifiers listed in this array.

> **Note**
>
>  Read this property only after adding the photo capture output to an [`AVCaptureSession`](../avcapturesession.md) object containing a video source. If the photo capture output isn’t connected to a session with a video source, this array is empty.
>
> Not all devices support RAW image capture. If the current device doesn’t support RAW capture, this array is empty.

This property supports key-value observing.

## See Also

### Determining supported pixel formats

- [`availablePhotoPixelFormatTypes`](availablephotopixelformattypes-6eyb.md) — The pixel formats the capture output supports for photo capture.
- [`supportedPhotoPixelFormatTypesForFileType:`](supportedphotopixelformattypesforfiletype_~3d1471.md) — Returns the list of uncompressed pixel formats supported for photo data in the specified file type.
- [`supportedRawPhotoPixelFormatTypesForFileType:`](supportedrawphotopixelformattypesforfiletype_~6a7dc8.md) — Returns the list of Bayer RAW pixel formats supported for photo data in the specified file type.
- [`isAppleProRAWPixelFormat(_:)`](isappleprorawpixelformat(__)~0b022f.md) — Returns a Boolean value that indicates whether the pixel format is an Apple ProRAW format.
- [`isBayerRAWPixelFormat(_:)`](isbayerrawpixelformat(__)~7d1d3d.md) — Returns a Boolean value that indicates whether the pixel format is a Bayer RAW format.
