---
title: "indicatesHorizontalFieldOfView"
path: /documentation/avfoundation/avmediacharacteristic/indicateshorizontalfieldofview
url: https://developer.apple.com/documentation/avfoundation/avmediacharacteristic/indicateshorizontalfieldofview
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# indicatesHorizontalFieldOfView

*Type Property*

A media characteristic that indicates the video track carries information related to the horizontal field of view.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
static let indicatesHorizontalFieldOfView: AVMediaCharacteristic
```

## Discussion

This media characteristic is present when the [`CMVideoFormatDescription`](../../coremedia/cmvideoformatdescription.md) includes a [`kCMFormatDescriptionExtension_HorizontalFieldOfView`](../../coremedia/kcmformatdescriptionextension_horizontalfieldofview.md) extension. This is not an indication that the field of view is expanded beyond or more narrow than typical horizontal fields of view.

The value of this characteristic is `public.indicates-horizontal-field-of-view`.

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
- [`carriesVideoStereoMetadata`](carriesvideostereometadata.md) — A media characteristic that indicates that the stereoscopic video track carries additional information related to the stereoscopic video.
- [`indicatesNonRectilinearProjection`](indicatesnonrectilinearprojection.md) — A media characteristic that indicates the video track carries information related to how it should be projected for display.
