---
title: "jpegPhotoDataRepresentation(forJPEGSampleBuffer:previewPhotoSampleBuffer:)"
path: /documentation/avfoundation/avcapturephotooutput/jpegphotodatarepresentation(forjpegsamplebuffer:previewphotosamplebuffer:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/jpegphotodatarepresentation(forjpegsamplebuffer:previewphotosamplebuffer:)
kind: method
module: AVFoundation
platforms: "iOS 10.0+ (deprecated 11.0), iPadOS 10.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1)"
---

# jpegPhotoDataRepresentation(forJPEGSampleBuffer:previewPhotoSampleBuffer:)

*Type Method*

Returns data in JPEG format corresponding to the captured photo in the specified sample buffer.

**Availability:** iOS 10.0+ (deprecated 11.0), iPadOS 10.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1)

```swift
class func jpegPhotoDataRepresentation(forJPEGSampleBuffer JPEGSampleBuffer: CMSampleBuffer, previewPhotoSampleBuffer: CMSampleBuffer?) -> Data?
```

## Parameters

- `JPEGSampleBuffer`: A sample buffer containing the JPEG photo capture result to be formatted for output.
- `previewPhotoSampleBuffer`: An optional additional sample buffer containing a preview-resolution version of the photo capture result, to be added to the JPEG output as a thumbnail image. Pass `nil` to skip adding a preview image to the output.

## Return Value

A data object containing a JPEG representation of the requested photo capture results, or `nil` if the sample buffers cannot be packaged for output.

## Discussion

After you request a photo capture with the [`capturePhoto(with:delegate:)`](capturephoto(with_delegate_)~bcf59a.md) method, the photo capture output delivers results to your delegate as one or more [`CMSampleBuffer`](../../coremedia/cmsamplebuffer.md) objects. (See the [`photoOutput(_:didFinishProcessingPhoto:previewPhoto:resolvedSettings:bracketSettings:error:)`](../avcapturephotocapturedelegate/photooutput(__didfinishprocessingphoto_previewphoto_resolvedsettings_bracketsettings_error_)~7570a5.md) method.) To repackage the sample buffer’s content for output as a JPEG file, use this class method. Optionally, you can include metadata in the resulting JPEG output by attaching it to the sample buffer before calling this method.

> **Important**
>
>  The `jpegSampleBuffer` parameter must reference a sample buffer from a JPEG capture. See the [`format`](../avcapturephotosettings/format.md) property for photo capture settings.

## See Also

### Getting formatted output

- [`dngPhotoDataRepresentation(forRawSampleBuffer:previewPhotoSampleBuffer:)`](dngphotodatarepresentation(forrawsamplebuffer_previewphotosamplebuffer_)~c38fee.md) — Returns data in digital negative (DNG) format corresponding to the captured RAW photo in the specified sample buffer. *(deprecated)*
