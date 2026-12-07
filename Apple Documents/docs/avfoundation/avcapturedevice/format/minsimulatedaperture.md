---
title: "minSimulatedAperture"
path: /documentation/avfoundation/avcapturedevice/format/minsimulatedaperture
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/minsimulatedaperture
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# minSimulatedAperture

*Instance Property*

Minimum supported shallow depth of field simulated aperture.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var minSimulatedAperture: Float { get }
```

## Discussion

On devices that do not support changing the simulated aperture value, this returns a value of `0`.

## See Also

### Determining Cinematic video support

- [`isCinematicVideoCaptureSupported`](iscinematicvideocapturesupported.md) — Indicates whether the format supports Cinematic Video capture.
- [`defaultSimulatedAperture`](defaultsimulatedaperture.md) — Default shallow depth of field simulated aperture.
- [`maxSimulatedAperture`](maxsimulatedaperture.md) — Maximum supported shallow depth of field simulated aperture.
- [`videoMaxZoomFactorForCinematicVideo`](videomaxzoomfactorforcinematicvideo.md) — Indicates the maximum zoom factor available for the [`videoZoomFactor`](../videozoomfactor.md) property when Cinematic Video capture is enabled on the device input.
- [`videoMinZoomFactorForCinematicVideo`](videominzoomfactorforcinematicvideo.md) — Indicates the minimum zoom factor available for the [`videoZoomFactor`](../videozoomfactor.md) property when Cinematic Video capture is enabled on the device input.
- [`videoFrameRateRangeForCinematicVideo`](videoframeraterangeforcinematicvideo.md) — Indicates the minimum / maximum frame rates available when Cinematic Video capture is enabled on the device input.
