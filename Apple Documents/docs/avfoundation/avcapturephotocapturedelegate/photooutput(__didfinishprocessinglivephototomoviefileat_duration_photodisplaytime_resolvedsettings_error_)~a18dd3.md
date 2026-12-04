---
title: "photoOutput(_:didFinishProcessingLivePhotoToMovieFileAt:duration:photoDisplayTime:resolvedSettings:error:)"
path: /documentation/avfoundation/avcapturephotocapturedelegate/photooutput(_:didfinishprocessinglivephototomoviefileat:duration:photodisplaytime:resolvedsettings:error:)
url: https://developer.apple.com/documentation/avfoundation/avcapturephotocapturedelegate/photooutput(_:didfinishprocessinglivephototomoviefileat:duration:photodisplaytime:resolvedsettings:error:)
kind: method
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# photoOutput(_:didFinishProcessingLivePhotoToMovieFileAt:duration:photoDisplayTime:resolvedSettings:error:)

*Instance Method*

Provides the delegate the movie file URL resulting from a Live Photo capture.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
optional func photoOutput(_ output: AVCapturePhotoOutput, didFinishProcessingLivePhotoToMovieFileAt outputFileURL: URL, duration: CMTime, photoDisplayTime: CMTime, resolvedSettings: AVCaptureResolvedPhotoSettings, error: (any Error)?)
```

## Parameters

- `output`: The photo output performing the capture.
- `outputFileURL`: The file URL at which the movie content of the Live Photo was written.
- `duration`: The duration of the Live Photo movie.
- `photoDisplayTime`: The timestamp within the movie to which the still image part of the Live Photo corresponds.
- `resolvedSettings`: An object describing the settings used for this capture. Match this object’s [`uniqueID`](../avcapturephotosettings/uniqueid.md) value to the [`uniqueID`](../avcapturephotosettings/uniqueid.md) property of the photo settings object you initiated capture with to determine which capture request this delegate call corresponds to. You can also use this object to find out which values the photo output has chosen for automatic settings.
- `error`: If the capture process could not proceed successfully, an error object describing the failure; otherwise, `nil`.

## Mentioned in

- [Capturing and saving Live Photos](../capturing-and-saving-live-photos.md)
- [Tracking photo capture progress](../tracking-photo-capture-progress.md)

## Discussion

Use this method to receive the results of a Live Photo capture. When the photo output calls this method, the movie component of the Live Photo has been written to the location specified by the `outputFileURL` parameter and the Live Photo is ready for consumption. (To receive the still image component of the Live Photo, implement the [`photoOutput(_:didFinishProcessingPhoto:previewPhoto:resolvedSettings:bracketSettings:error:)`](photooutput(__didfinishprocessingphoto_previewphoto_resolvedsettings_bracketsettings_error_)~7570a5.md) method.)

> **Tip**
>
>  To add captured Live Photos to the user’s Photos library, use the [`PHAssetCreationRequest`](../../photos/phassetcreationrequest.md) class. To use Live Photos from the Photos library, use the [`PHLivePhoto`](../../photos/phlivephoto.md) and [`PHLivePhotoView`](../../photosui/phlivephotoview.md) classes. To display Live Photo content on the web, use the [`LivePhotosKit JS`](../../livephotoskitjs.md) framework.

You don’t need to implement this method if you’re not requesting Live Photo capture.

> **Important**
>
>  You must implement this method if you request Live Photo capture (by setting the [`livePhotoMovieFileURL`](../avcapturephotosettings/livephotomoviefileurl.md) property of your photo settings object). The photo output validates this requirement when you call its [`capturePhoto(with:delegate:)`](../avcapturephotooutput/capturephoto(with_delegate_)~bcf59a.md) method; if your delegate does not implement the correct methods, the photo output raises an exception.

The photo output calls this method only once for each Live Photo capture.

## See Also

### Receiving capture results

- [`photoOutput(_:didFinishProcessingPhoto:error:)`](photooutput(__didfinishprocessingphoto_error_)~f724c2.md) — Provides the delegate with the captured image and associated metadata resulting from a photo capture.
- [`photoOutput(_:didFinishRecordingLivePhotoMovieForEventualFileAt:resolvedSettings:)`](photooutput(__didfinishrecordinglivephotomovieforeventualfileat_resolvedsettings_)~ee76d7.md) — Notifies the delegate that the movie content of a Live Photo has finished recording.
- [`photoOutput(_:didFinishCapturingDeferredPhotoProxy:error:)`](photooutput(__didfinishcapturingdeferredphotoproxy_error_)~d3a1d0.md) — Tells the delegate when the system finishes capturing the photo proxy.
- [`photoOutput(_:didFinishProcessingPhoto:previewPhoto:resolvedSettings:bracketSettings:error:)`](photooutput(__didfinishprocessingphoto_previewphoto_resolvedsettings_bracketsettings_error_)~7570a5.md) — Provides the delegate a captured image in a processed format (such as JPEG). *(deprecated)*
- [`photoOutput(_:didFinishProcessingRawPhoto:previewPhoto:resolvedSettings:bracketSettings:error:)`](photooutput(__didfinishprocessingrawphoto_previewphoto_resolvedsettings_bracketsettings_error_)~b2b2ae.md) — Provides the delegate a captured image in RAW format. *(deprecated)*
