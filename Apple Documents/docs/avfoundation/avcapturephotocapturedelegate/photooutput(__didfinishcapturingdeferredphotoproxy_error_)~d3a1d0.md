---
title: "photoOutput(_:didFinishCapturingDeferredPhotoProxy:error:)"
path: /documentation/avfoundation/avcapturephotocapturedelegate/photooutput(_:didfinishcapturingdeferredphotoproxy:error:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephotocapturedelegate/photooutput(_:didfinishcapturingdeferredphotoproxy:error:)
kind: method
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+"
---

# photoOutput(_:didFinishCapturingDeferredPhotoProxy:error:)

*Instance Method*

Tells the delegate when the system finishes capturing the photo proxy.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+

```swift
optional func photoOutput(_ output: AVCapturePhotoOutput, didFinishCapturingDeferredPhotoProxy deferredPhotoProxy: AVCaptureDeferredPhotoProxy?, error: (any Error)?)
```

## Parameters

- `output`: The output instance.
- `deferredPhotoProxy`: A [`AVCaptureDeferredPhotoProxy`](../avcapturedeferredphotoproxy.md) instance that contains a proxy [CVPixelBuffer](../../corevideo/cvpixelbuffer-q2e.md) as a placeholder for the final image.
- `error`: If the system couldn’t create the photo proxy, or any of the underlying intermediate files, an error object that describes the failure.

## Discussion

You can use the output’s [`fileDataRepresentation()`](../avcapturephoto/filedatarepresentation().md) with [`PHAssetCreationRequest`](../../photos/phassetcreationrequest.md) to eventually produce the final, processed photo into the user’s Photo Library. Add the in-memory proxy file data representation to the photo library as quickly as possible after this call to ensure that the photo library can begin background processing. It’s also important so that the intermediates aren’t removed by a periodic clean-up job looking for abandoned intermediates produced by using the deferred photo processing APIs.

Your delegate implementation must adopt this method to opt into deferred photo processing, otherwise calling [`capturePhoto(with:delegate:)`](../avcapturephotooutput/capturephoto(with_delegate_)~bcf59a.md) throws an exception.

## See Also

### Receiving capture results

- [`photoOutput(_:didFinishProcessingPhoto:error:)`](photooutput(__didfinishprocessingphoto_error_)~f724c2.md) — Provides the delegate with the captured image and associated metadata resulting from a photo capture.
- [`photoOutput(_:didFinishRecordingLivePhotoMovieForEventualFileAt:resolvedSettings:)`](photooutput(__didfinishrecordinglivephotomovieforeventualfileat_resolvedsettings_)~ee76d7.md) — Notifies the delegate that the movie content of a Live Photo has finished recording.
- [`photoOutput(_:didFinishProcessingLivePhotoToMovieFileAt:duration:photoDisplayTime:resolvedSettings:error:)`](photooutput(__didfinishprocessinglivephototomoviefileat_duration_photodisplaytime_resolvedsettings_error_)~a18dd3.md) — Provides the delegate the movie file URL resulting from a Live Photo capture.
- [`photoOutput(_:didFinishProcessingPhoto:previewPhoto:resolvedSettings:bracketSettings:error:)`](photooutput(__didfinishprocessingphoto_previewphoto_resolvedsettings_bracketsettings_error_)~7570a5.md) — Provides the delegate a captured image in a processed format (such as JPEG). *(deprecated)*
- [`photoOutput(_:didFinishProcessingRawPhoto:previewPhoto:resolvedSettings:bracketSettings:error:)`](photooutput(__didfinishprocessingrawphoto_previewphoto_resolvedsettings_bracketsettings_error_)~b2b2ae.md) — Provides the delegate a captured image in RAW format. *(deprecated)*
