---
title: "nominalFocalLengthIn35mmFilm"
path: /documentation/avfoundation/avcapturedevice/nominalfocallengthin35mmfilm
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/nominalfocallengthin35mmfilm
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# nominalFocalLengthIn35mmFilm

*Instance Property*

The nominal 35mm equivalent focal length of the capture device’s lens.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
var nominalFocalLengthIn35mmFilm: Float { get }
```

## Discussion

This value represents a nominal measurement of the device’s field of view, expressed as a 35mm equivalent focal length, measured diagonally. The value is similar to the `FocalLengthIn35mmFormat` EXIF entry (see [`kCGImagePropertyExifFocalLenIn35mmFilm`](../../imageio/kcgimagepropertyexiffocallenin35mmfilm.md)) for a photo captured using the device’s format where [`isHighestPhotoQualitySupported`](format/ishighestphotoqualitysupported.md) is `true` or when you’ve configured the session with the [`photo`](../avcapturesession/preset/photo.md) preset.

This property value is `0` for virtual devices and external cameras.
