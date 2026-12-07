---
title: "dngPhotoDataRepresentation(forRawSampleBuffer:previewPhotoSampleBuffer:)"
path: /documentation/avfoundation/avcapturephotooutput/dngphotodatarepresentation(forrawsamplebuffer:previewphotosamplebuffer:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/dngphotodatarepresentation(forrawsamplebuffer:previewphotosamplebuffer:)
kind: method
module: AVFoundation
platforms: "iOS 10.0+ (deprecated 11.0), iPadOS 10.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# dngPhotoDataRepresentation(forRawSampleBuffer:previewPhotoSampleBuffer:)

*Type Method*

Returns data in digital negative (DNG) format corresponding to the captured RAW photo in the specified sample buffer.

**Availability:** iOS 10.0+ (deprecated 11.0), iPadOS 10.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
class func dngPhotoDataRepresentation(forRawSampleBuffer rawSampleBuffer: CMSampleBuffer, previewPhotoSampleBuffer: CMSampleBuffer?) -> Data?
```

## Parameters

- `rawSampleBuffer`: A sample buffer containing the RAW photo capture result to be formatted for output.
- `previewPhotoSampleBuffer`: An optional additional sample buffer containing a preview-resolution version of the photo capture result, to be added to the DNG output as a thumbnail image. Pass `nil` to skip adding a preview image to the output.

## Return Value

A data object containing a DNG representation of the requested photo capture results, or `nil` if the sample buffers cannot be packaged for output.

## Discussion

After you request a photo capture with the [`capturePhoto(with:delegate:)`](capturephoto(with_delegate_)~bcf59a.md) method, the photo capture output delivers results to your delegate as one or more [`CMSampleBuffer`](../../coremedia/cmsamplebuffer.md) objects. (See the [`photoOutput(_:didFinishProcessingRawPhoto:previewPhoto:resolvedSettings:bracketSettings:error:)`](../avcapturephotocapturedelegate/photooutput(__didfinishprocessingrawphoto_previewphoto_resolvedsettings_bracketsettings_error_)~b2b2ae.md) method.) To repackage the sample buffer’s content for output as a DNG file, use this class method. Optionally, you can include metadata in the resulting DNG output by attaching it to the sample buffer before calling this method.

> **Important**
>
>  The `rawSampleBuffer` parameter must reference a sample buffer from a RAW capture. See the [`rawPhotoPixelFormatType`](../avcapturephotosettings/rawphotopixelformattype.md) property for photo capture settings.

## See Also

### Getting formatted output

- [`jpegPhotoDataRepresentation(forJPEGSampleBuffer:previewPhotoSampleBuffer:)`](jpegphotodatarepresentation(forjpegsamplebuffer_previewphotosamplebuffer_)~41930f.md) — Returns data in JPEG format corresponding to the captured photo in the specified sample buffer. *(deprecated)*
