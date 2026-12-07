---
title: "visual"
path: /documentation/avfoundation/avmediacharacteristic/visual
url: https://developer.apple.com/documentation/avfoundation/avmediacharacteristic/visual
kind: property
module: AVFoundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+"
---

# visual

*Type Property*

A media characteristic that indicates that a track or media selection option includes visual content.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.7+, tvOS 9.0+, visionOS 1.0+, watchOS 1.0+

```swift
static let visual: AVMediaCharacteristic
```

## Mentioned in

- [Selecting subtitles and alternative audio tracks](../selecting-subtitles-and-alternative-audio-tracks.md)

## Discussion

Media types with this characteristic include [`video`](../avmediatype/video.md), [`subtitle`](../avmediatype/subtitle.md), and [`closedCaption`](../avmediatype/closedcaption.md).

## See Also

### Visual

- [`containsAlphaChannel`](containsalphachannel.md) — A media characteristic that indicates that a track contains an alpha channel.
- [`containsHDRVideo`](containshdrvideo.md) — A media characteristic that indicates that a track contains HDR video.
- [`frameBased`](framebased.md) — A media characteristic that indicates that a track or media selection option includes frame-based content.
- [`usesWideGamutColorSpace`](useswidegamutcolorspace.md) — A media characteristic that indicates that a track uses a wide-gamut color space.
- [`containsStereoMultiviewVideo`](containsstereomultiviewvideo.md) — A media characteristic that indicates that a track contains stereoscopic video captured in a multiview compression format.
- [`carriesVideoStereoMetadata`](carriesvideostereometadata.md) — A media characteristic that indicates that the stereoscopic video track carries additional information related to the stereoscopic video.
- [`indicatesHorizontalFieldOfView`](indicateshorizontalfieldofview.md) — A media characteristic that indicates the video track carries information related to the horizontal field of view.
- [`indicatesNonRectilinearProjection`](indicatesnonrectilinearprojection.md) — A media characteristic that indicates the video track carries information related to how it should be projected for display.
