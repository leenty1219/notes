---
title: "containsAlphaChannel"
path: /documentation/avfoundation/avmediacharacteristic/containsalphachannel
url: https://developer.apple.com/documentation/avfoundation/avmediacharacteristic/containsalphachannel
kind: property
module: AVFoundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# containsAlphaChannel

*Type Property*

A media characteristic that indicates that a track contains an alpha channel.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
static let containsAlphaChannel: AVMediaCharacteristic
```

## Discussion

To determine whether the alpha is straight or pre-multiplied, look for a format description extension with key [`kCMFormatDescriptionExtension_AlphaChannelMode`](../../coremedia/kcmformatdescriptionextension_alphachannelmode.md).

## See Also

### Visual

- [`visual`](visual.md) — A media characteristic that indicates that a track or media selection option includes visual content.
- [`containsHDRVideo`](containshdrvideo.md) — A media characteristic that indicates that a track contains HDR video.
- [`frameBased`](framebased.md) — A media characteristic that indicates that a track or media selection option includes frame-based content.
- [`usesWideGamutColorSpace`](useswidegamutcolorspace.md) — A media characteristic that indicates that a track uses a wide-gamut color space.
- [`containsStereoMultiviewVideo`](containsstereomultiviewvideo.md) — A media characteristic that indicates that a track contains stereoscopic video captured in a multiview compression format.
- [`carriesVideoStereoMetadata`](carriesvideostereometadata.md) — A media characteristic that indicates that the stereoscopic video track carries additional information related to the stereoscopic video.
- [`indicatesHorizontalFieldOfView`](indicateshorizontalfieldofview.md) — A media characteristic that indicates the video track carries information related to the horizontal field of view.
- [`indicatesNonRectilinearProjection`](indicatesnonrectilinearprojection.md) — A media characteristic that indicates the video track carries information related to how it should be projected for display.
