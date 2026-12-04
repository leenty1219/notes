---
title: "quickTimeMetadataKeyFullFrameRatePlaybackIntent"
path: /documentation/avfoundation/avmetadatakey/quicktimemetadatakeyfullframerateplaybackintent
url: https://developer.apple.com/documentation/avfoundation/avmetadatakey/quicktimemetadatakeyfullframerateplaybackintent
kind: property
module: AVFoundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# quickTimeMetadataKeyFullFrameRatePlaybackIntent

*Type Property*

An key that represents whether this movie should play at full frame rate.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
static let quickTimeMetadataKeyFullFrameRatePlaybackIntent: AVMetadataKey
```

## Discussion

Some apps play movies recorded at frame rates of 120fps or higher in slow motion. If your app records high-frame-rate movies, you can add this movie-level metadata to indicate whether the movie intends to play at the full frame rate (1) or at a slow motion rate (0). Apps that play movies may use this metadata, when present, to guide their behavior.

## See Also

### QuickTime metadata keys

- [`quickTimeMetadataKeyAccessibilityDescription`](quicktimemetadatakeyaccessibilitydescription.md) — A key that represents the accessibility description for the movie file content.
- [`quickTimeMetadataKeyAlbum`](quicktimemetadatakeyalbum.md) — A key that represents the name of the album or collection in QuickTime.
- [`quickTimeMetadataKeyArranger`](quicktimemetadatakeyarranger.md) — A key that represents the name of the arranger of the movie file content.
- [`quickTimeMetadataKeyArtist`](quicktimemetadatakeyartist.md) — A key that represents the name of the artist of the movie file content.
- [`quickTimeMetadataKeyArtwork`](quicktimemetadatakeyartwork.md) — A key that represents an image relating to the movie file content.
- [`quickTimeMetadataKeyAuthor`](quicktimemetadatakeyauthor.md) — A key that represents the name of the author of the movie file content.
- [`quickTimeMetadataKeyCameraFocalLength35mmEquivalent`](quicktimemetadatakeycamerafocallength35mmequivalent.md) — A value of type kCMMetadataBaseDataType_UTF8 indicating focal length normalized to the 35mm film equivalent value (e.g. “50.00mm”).
- [`quickTimeMetadataKeyCameraFrameReadoutTime`](quicktimemetadatakeycameraframereadouttime.md) — A key that represents the camera frame readout time in QuickTime.
- [`quickTimeMetadataKeyCameraISOSensitivity`](quicktimemetadatakeycameraisosensitivity.md) — A value of type kCMMetadataBaseDataType_UTF8 indicating the sensitivity of the camera to light in terms of ISO exposure index (e.g. “800”). See SMPTE RDD 18.
- [`quickTimeMetadataKeyCameraIdentifier`](quicktimemetadatakeycameraidentifier.md) — A key that represents the camera identifier in QuickTime.
- [`quickTimeMetadataKeyCameraLensIrisFNumber`](quicktimemetadatakeycameralensirisfnumber.md) — A value of type kCMMetadataBaseDataType_UTF8 indicating measure of the amount of light transmitted through the lens. It is the focal length divided by the effective lens aperture diameter (e.g. “F2.8” or “2.8”).
- [`quickTimeMetadataKeyCameraLensModel`](quicktimemetadatakeycameralensmodel.md) — A value of type kCMMetadataBaseDataType_UTF8 indicating the lens model (e.g. “iPhone 16 Pro back camera 6.765mm f/1.78”).
- [`quickTimeMetadataKeyCameraShutterSpeedAngle`](quicktimemetadatakeycamerashutterspeedangle.md) — A value of type kCMMetadataBaseDataType_UTF8 indicating the exposure period expressed as an angle in minutes (1/60 degree) (e.g. “21600” or “360.00deg””).
- [`quickTimeMetadataKeyCameraShutterSpeedTime`](quicktimemetadatakeycamerashutterspeedtime.md) — A value of type kCMMetadataBaseDataType_UTF8 indicating the exposure period expressed as a time per one frame/field period in seconds.
- [`quickTimeMetadataKeyCameraWhiteBalance`](quicktimemetadatakeycamerawhitebalance.md) — A value of type kCMMetadataBaseDataType_UTF8 indicating the white balance value defined by the temperature in Kelvin units (e.g. “5500K” or “5500”). See SMPTE RDD 18.
