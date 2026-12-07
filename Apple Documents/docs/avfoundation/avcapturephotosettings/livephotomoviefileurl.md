---
title: "livePhotoMovieFileURL"
path: /documentation/avfoundation/avcapturephotosettings/livephotomoviefileurl
url: https://developer.apple.com/documentation/avfoundation/avcapturephotosettings/livephotomoviefileurl
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+"
---

# livePhotoMovieFileURL

*Instance Property*

A URL at which to write Live Photo movie output.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 14.0+, tvOS 17.0+

```swift
var livePhotoMovieFileURL: URL? { get set }
```

## Discussion

Live Photos capture both a still image and a short movie, which the system presents together in user interfaces such as the Photos app. By default, this property’s value is `nil`, disabling Live Photo capture. Set this property to a file URL to capture Live Photos.

When you enable Live Photo capture, the following requirements apply:

- The photo output’s [`isLivePhotoCaptureEnabled`](../avcapturephotooutput/islivephotocaptureenabled.md) property must be [`true`](../../swift/true.md), and its and [`isLivePhotoCaptureSuspended`](../avcapturephotooutput/islivephotocapturesuspended.md) property must be [`false`](../../swift/false.md).
- The URL you specify must be a file URL to an accessible location in your app’s sandbox.
- Your delegate object must implement the [`photoOutput(_:didFinishProcessingLivePhotoToMovieFileAt:duration:photoDisplayTime:resolvedSettings:error:)`](../avcapturephotocapturedelegate/photooutput(__didfinishprocessinglivephototomoviefileat_duration_photodisplaytime_resolvedsettings_error_)~a18dd3.md) method.

The capture output validates these requirements when you call the [`capturePhoto(with:delegate:)`](../avcapturephotooutput/capturephoto(with_delegate_)~bcf59a.md) method. If your settings and delegate don’t meet these requirements, that method raises an exception.

## See Also

### Configuring Live Photo settings

- [`livePhotoMovieMetadata`](livephotomoviemetadata.md) — A dictionary of metadata to include in the Live Photo movie file.
- [`livePhotoVideoCodecType`](livephotovideocodectype.md) — The video codec to use for encoding the movie portion of Live Photo output.
