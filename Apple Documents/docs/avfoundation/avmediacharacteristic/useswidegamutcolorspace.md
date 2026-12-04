---
title: "usesWideGamutColorSpace"
path: /documentation/avfoundation/avmediacharacteristic/useswidegamutcolorspace
url: https://developer.apple.com/documentation/avfoundation/avmediacharacteristic/useswidegamutcolorspace
kind: property
module: AVFoundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# usesWideGamutColorSpace

*Type Property*

A media characteristic that indicates that a track uses a wide-gamut color space.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
static let usesWideGamutColorSpace: AVMediaCharacteristic
```

## Mentioned in

- [Tagging media with video color information](../tagging-media-with-video-color-information.md)

## Discussion

Tracks that use a wide-gamut color space may use colors that can’t be accurately represented in standard RGB mode.

## See Also

### Visual

- [`visual`](visual.md) — A media characteristic that indicates that a track or media selection option includes visual content.
- [`containsAlphaChannel`](containsalphachannel.md) — A media characteristic that indicates that a track contains an alpha channel.
- [`containsHDRVideo`](containshdrvideo.md) — A media characteristic that indicates that a track contains HDR video.
- [`frameBased`](framebased.md) — A media characteristic that indicates that a track or media selection option includes frame-based content.
- [`containsStereoMultiviewVideo`](containsstereomultiviewvideo.md) — A media characteristic that indicates that a track contains stereoscopic video captured in a multiview compression format.
- [`carriesVideoStereoMetadata`](carriesvideostereometadata.md) — A media characteristic that indicates that the stereoscopic video track carries additional information related to the stereoscopic video.
- [`indicatesHorizontalFieldOfView`](indicateshorizontalfieldofview.md) — A media characteristic that indicates the video track carries information related to the horizontal field of view.
- [`indicatesNonRectilinearProjection`](indicatesnonrectilinearprojection.md) — A media characteristic that indicates the video track carries information related to how it should be projected for display.
