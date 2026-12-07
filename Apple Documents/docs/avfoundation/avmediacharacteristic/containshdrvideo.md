---
title: "containsHDRVideo"
path: /documentation/avfoundation/avmediacharacteristic/containshdrvideo
url: https://developer.apple.com/documentation/avfoundation/avmediacharacteristic/containshdrvideo
kind: property
module: AVFoundation
platforms: "iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+"
---

# containsHDRVideo

*Type Property*

A media characteristic that indicates that a track contains HDR video.

**Availability:** iOS 14.0+, iPadOS 14.0+, Mac Catalyst 14.0+, macOS 11.0+, tvOS 14.0+, visionOS 1.0+

```swift
static let containsHDRVideo: AVMediaCharacteristic
```

## Discussion

HDR video contains extended dynamic range that requires explicit support when compositing. The system infers this characteristic from the format description of the associated track.

The value of this characteristic is `public.contains-hdr-video`.

## See Also

### Visual

- [`visual`](visual.md) — A media characteristic that indicates that a track or media selection option includes visual content.
- [`containsAlphaChannel`](containsalphachannel.md) — A media characteristic that indicates that a track contains an alpha channel.
- [`frameBased`](framebased.md) — A media characteristic that indicates that a track or media selection option includes frame-based content.
- [`usesWideGamutColorSpace`](useswidegamutcolorspace.md) — A media characteristic that indicates that a track uses a wide-gamut color space.
- [`containsStereoMultiviewVideo`](containsstereomultiviewvideo.md) — A media characteristic that indicates that a track contains stereoscopic video captured in a multiview compression format.
- [`carriesVideoStereoMetadata`](carriesvideostereometadata.md) — A media characteristic that indicates that the stereoscopic video track carries additional information related to the stereoscopic video.
- [`indicatesHorizontalFieldOfView`](indicateshorizontalfieldofview.md) — A media characteristic that indicates the video track carries information related to the horizontal field of view.
- [`indicatesNonRectilinearProjection`](indicatesnonrectilinearprojection.md) — A media characteristic that indicates the video track carries information related to how it should be projected for display.
