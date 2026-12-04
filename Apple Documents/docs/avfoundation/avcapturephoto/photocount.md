---
title: "photoCount"
path: /documentation/avfoundation/avcapturephoto/photocount
url: https://developer.apple.com/documentation/avfoundation/avcapturephoto/photocount
kind: property
module: AVFoundation
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+"
---

# photoCount

*Instance Property*

The 1-based index of this photo capture relative to other results from the same capture request.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 14.0+, macOS 10.15+, tvOS 17.0+

```swift
var photoCount: Int { get }
```

## Mentioned in

- [Capturing a bracketed photo sequence](../capturing-a-bracketed-photo-sequence.md)
- [Tracking photo capture progress](../tracking-photo-capture-progress.md)

## Discussion

The [`expectedPhotoCount`](../avcaptureresolvedphotosettings/expectedphotocount.md) property of this capture result’s [`resolvedSettings`](resolvedsettings.md) object indicates the total number of images that will be returned for a given capture request. When your delegate’s [`photoOutput(_:didFinishProcessingPhoto:error:)`](../avcapturephotocapturedelegate/photooutput(__didfinishprocessingphoto_error_)~f724c2.md) method receives a photo whose [`photoCount`](photocount.md) value  matches the [`expectedPhotoCount`](../avcaptureresolvedphotosettings/expectedphotocount.md) value, you know you’ve received the last one for the given capture request.

## See Also

### Resolving photo capture requests

- [`resolvedSettings`](resolvedsettings.md) — The settings object that was used to request this photo capture.
- [`timestamp`](timestamp.md) — The time at which the image was captured.
