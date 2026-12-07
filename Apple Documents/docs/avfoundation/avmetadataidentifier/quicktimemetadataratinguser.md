---
title: "quickTimeMetadataRatingUser"
path: /documentation/avfoundation/avmetadataidentifier/quicktimemetadataratinguser
url: https://developer.apple.com/documentation/avfoundation/avmetadataidentifier/quicktimemetadataratinguser
kind: property
module: AVFoundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# quickTimeMetadataRatingUser

*Type Property*

An identifier that represents the rating or relative value of the movie.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
static let quickTimeMetadataRatingUser: AVMetadataIdentifier
```

## Discussion

This number can range from `0.0` to `5.0`. A value of `0.0` indicates that the user hasn’t rated the movie.

## See Also

### QuickTime metadata identifiers

- [`quickTimeMetadataAIMEData`](quicktimemetadataaimedata.md) — A value of type kCMMetadataBaseDataType_RawData
- [`quickTimeMetadataAccessibilityDescription`](quicktimemetadataaccessibilitydescription.md) — An identifier that represents the accessibility description for the movie file content.
- [`quickTimeMetadataAlbum`](quicktimemetadataalbum.md) — An identifier that represents the name of the album or collection in QuickTime.
- [`quickTimeMetadataArranger`](quicktimemetadataarranger.md) — An identifier that represents the name of the arranger of the movie file content.
- [`quickTimeMetadataArtist`](quicktimemetadataartist.md) — An identifier that represents the name of the artist of the movie file content.
- [`quickTimeMetadataArtwork`](quicktimemetadataartwork.md) — An identifier that represents an image relating to the movie file content.
- [`quickTimeMetadataAuthor`](quicktimemetadataauthor.md) — An identifier that represents the name of the author of the movie file content.
- [`quickTimeMetadataAutoLivePhoto`](quicktimemetadataautolivephoto.md) — An identifier that represents whether the live photo movie used auto mode.
- [`quickTimeMetadataCameraFocalLength35mmEquivalent`](quicktimemetadatacamerafocallength35mmequivalent.md) — A value of type kCMMetadataBaseDataType_UTF8 indicating focal length normalized to the 35mm film equivalent value (e.g. “50.00mm”).
- [`quickTimeMetadataCameraFrameReadoutTime`](quicktimemetadatacameraframereadouttime.md) — An identifier that represents the camera frame readout time in QuickTime.
- [`quickTimeMetadataCameraISOSensitivity`](quicktimemetadatacameraisosensitivity.md) — A value of type kCMMetadataBaseDataType_UTF8 indicating the sensitivity of the camera to light in terms of ISO exposure index (e.g. “800”). See SMPTE RDD 18.
- [`quickTimeMetadataCameraIdentifier`](quicktimemetadatacameraidentifier.md) — An identifier that represents the camera identifier in QuickTime.
- [`quickTimeMetadataCameraLensIrisFNumber`](quicktimemetadatacameralensirisfnumber.md) — A value of type kCMMetadataBaseDataType_UTF8 indicating measure of the amount of light transmitted through the lens. It is the focal length divided by the effective lens aperture diameter (e.g. “F2.8” or “2.8”).
- [`quickTimeMetadataCameraLensModel`](quicktimemetadatacameralensmodel.md) — A value of type kCMMetadataBaseDataType_UTF8 indicating the lens model (e.g. “iPhone 16 Pro back camera 6.765mm f/1.78”).
- [`quickTimeMetadataCameraShutterSpeedAngle`](quicktimemetadatacamerashutterspeedangle.md) — A value of type kCMMetadataBaseDataType_UTF8 indicating the exposure period expressed as an angle in minutes (1/60 degree) (e.g. “21600” or “360.00deg””).
