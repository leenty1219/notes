---
title: "defaultSimulatedAperture"
path: /documentation/avfoundation/avcapturedevice/format/defaultsimulatedaperture
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/defaultsimulatedaperture
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# defaultSimulatedAperture

*Instance Property*

Default shallow depth of field simulated aperture.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var defaultSimulatedAperture: Float { get }
```

## Discussion

This property return a non-zero value on devices that support the shallow depth of field effect.

## See Also

### Determining Cinematic video support

- [`isCinematicVideoCaptureSupported`](iscinematicvideocapturesupported.md) — Indicates whether the format supports Cinematic Video capture.
- [`minSimulatedAperture`](minsimulatedaperture.md) — Minimum supported shallow depth of field simulated aperture.
- [`maxSimulatedAperture`](maxsimulatedaperture.md) — Maximum supported shallow depth of field simulated aperture.
- [`videoMaxZoomFactorForCinematicVideo`](videomaxzoomfactorforcinematicvideo.md) — Indicates the maximum zoom factor available for the [`videoZoomFactor`](../videozoomfactor.md) property when Cinematic Video capture is enabled on the device input.
- [`videoMinZoomFactorForCinematicVideo`](videominzoomfactorforcinematicvideo.md) — Indicates the minimum zoom factor available for the [`videoZoomFactor`](../videozoomfactor.md) property when Cinematic Video capture is enabled on the device input.
- [`videoFrameRateRangeForCinematicVideo`](videoframeraterangeforcinematicvideo.md) — Indicates the minimum / maximum frame rates available when Cinematic Video capture is enabled on the device input.
