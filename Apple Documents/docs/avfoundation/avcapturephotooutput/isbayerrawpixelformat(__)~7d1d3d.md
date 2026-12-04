---
title: "isBayerRAWPixelFormat(_:)"
path: /documentation/avfoundation/avcapturephotooutput/isbayerrawpixelformat(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/isbayerrawpixelformat(_:)
kind: method
module: AVFoundation
platforms: "iOS 14.3+, iPadOS 14.3+, Mac Catalyst 14.3+, tvOS 17.0+"
---

# isBayerRAWPixelFormat(_:)

*Type Method*

Returns a Boolean value that indicates whether the pixel format is a Bayer RAW format.

**Availability:** iOS 14.3+, iPadOS 14.3+, Mac Catalyst 14.3+, tvOS 17.0+

```swift
class func isBayerRAWPixelFormat(_ pixelFormat: OSType) -> Bool
```

## Parameters

- `pixelFormat`: The pixel format to query.

## Return Value

[`true`](../../swift/true.md) if the pixel format is a Bayer RAW format, otherwise [`false`](../../swift/false.md).

## Mentioned in

- [Capturing photos in RAW and Apple ProRAW formats](../capturing-photos-in-raw-and-apple-proraw-formats.md)

## See Also

### Determining supported pixel formats

- [`availablePhotoPixelFormatTypes`](availablephotopixelformattypes-3ydgm.md) — The pixel formats the capture output supports for photo capture.
- [`availableRawPhotoPixelFormatTypes`](availablerawphotopixelformattypes-9t9k5.md) — The pixel formats the capture output supports for RAW photo capture.
- [`supportedPhotoPixelFormatTypes(for:)`](supportedphotopixelformattypes(for_)~962c25.md) — Returns the list of uncompressed pixel formats supported for photo data in the specified file type.
- [`supportedRawPhotoPixelFormatTypes(for:)`](supportedrawphotopixelformattypes(for_)~91412d.md) — Returns the list of Bayer RAW pixel formats supported for photo data in the specified file type.
- [`isAppleProRAWPixelFormat(_:)`](isappleprorawpixelformat(__)~0b022f.md) — Returns a Boolean value that indicates whether the pixel format is an Apple ProRAW format.
