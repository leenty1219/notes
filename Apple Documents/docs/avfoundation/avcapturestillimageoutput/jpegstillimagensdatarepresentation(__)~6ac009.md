---
title: "jpegStillImageNSDataRepresentation(_:)"
path: /documentation/avfoundation/avcapturestillimageoutput/jpegstillimagensdatarepresentation(_:)
url: https://developer.apple.com/documentation/avfoundation/avcapturestillimageoutput/jpegstillimagensdatarepresentation(_:)
kind: method
module: AVFoundation
platforms: "iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.15)"
---

# jpegStillImageNSDataRepresentation(_:)

*Type Method*

Returns an `NSData` representation of a still image data and metadata attachments in a JPEG sample buffer.

**Availability:** iOS 4.0+ (deprecated 10.0), iPadOS 4.0+ (deprecated 10.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.7+ (deprecated 10.15)

```swift
class func jpegStillImageNSDataRepresentation(_ jpegSampleBuffer: CMSampleBuffer) -> Data?
```

## Parameters

- `jpegSampleBuffer`: The sample buffer carrying JPEG image data, optionally with `Exif` metadata sample buffer attachments.

  This method throws an [`invalidArgumentException`](../../foundation/nsexceptionname/invalidargumentexception.md) if `jpegSampleBuffer` is `NULL` or not in the JPEG format.

## Return Value

An `NSData` representation of `jpegSampleBuffer`.

## Discussion

This method merges the image data and `Exif` metadata sample buffer attachments without recompressing the image.

The returned `NSData` object is suitable for writing to disk.
