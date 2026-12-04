---
title: "carriesVideoStereoMetadata"
path: /documentation/avfoundation/avmediacharacteristic/carriesvideostereometadata
url: https://developer.apple.com/documentation/avfoundation/avmediacharacteristic/carriesvideostereometadata
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# carriesVideoStereoMetadata

*Type Property*

A media characteristic that indicates that the stereoscopic video track carries additional information related to the stereoscopic video.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
static let carriesVideoStereoMetadata: AVMediaCharacteristic
```

## Discussion

This characteristic doesnindicate whether the encoded video contains stereoscopic views. It instead indicates that it contains additional information that may influence the interpretation of those views and contribute to a better experience.

The value of this characteristic is `com.apple.quicktime.video.stereo-metadata`.

> **Note**
>
>  The presence of this characteristic is strictly inferred from the format description of the associated track.

## See Also

### Visual

- [`visual`](visual.md) — A media characteristic that indicates that a track or media selection option includes visual content.
- [`containsAlphaChannel`](containsalphachannel.md) — A media characteristic that indicates that a track contains an alpha channel.
- [`containsHDRVideo`](containshdrvideo.md) — A media characteristic that indicates that a track contains HDR video.
- [`frameBased`](framebased.md) — A media characteristic that indicates that a track or media selection option includes frame-based content.
- [`usesWideGamutColorSpace`](useswidegamutcolorspace.md) — A media characteristic that indicates that a track uses a wide-gamut color space.
- [`containsStereoMultiviewVideo`](containsstereomultiviewvideo.md) — A media characteristic that indicates that a track contains stereoscopic video captured in a multiview compression format.
- [`indicatesHorizontalFieldOfView`](indicateshorizontalfieldofview.md) — A media characteristic that indicates the video track carries information related to the horizontal field of view.
- [`indicatesNonRectilinearProjection`](indicatesnonrectilinearprojection.md) — A media characteristic that indicates the video track carries information related to how it should be projected for display.
