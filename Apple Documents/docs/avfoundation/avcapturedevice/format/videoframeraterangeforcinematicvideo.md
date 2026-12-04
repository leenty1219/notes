---
title: "videoFrameRateRangeForCinematicVideo"
path: /documentation/avfoundation/avcapturedevice/format/videoframeraterangeforcinematicvideo
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/videoframeraterangeforcinematicvideo
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# videoFrameRateRangeForCinematicVideo

*Instance Property*

Indicates the minimum / maximum frame rates available when Cinematic Video capture is enabled on the device input.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var videoFrameRateRangeForCinematicVideo: AVFrameRateRange? { get }
```

## Discussion

Devices may support a limited frame rate range when Cinematic Video capture is active. If this device format does not support Cinematic Video capture, this property returns `nil`.

## See Also

### Determining Cinematic video support

- [`isCinematicVideoCaptureSupported`](iscinematicvideocapturesupported.md) — Indicates whether the format supports Cinematic Video capture.
- [`defaultSimulatedAperture`](defaultsimulatedaperture.md) — Default shallow depth of field simulated aperture.
- [`minSimulatedAperture`](minsimulatedaperture.md) — Minimum supported shallow depth of field simulated aperture.
- [`maxSimulatedAperture`](maxsimulatedaperture.md) — Maximum supported shallow depth of field simulated aperture.
- [`videoMaxZoomFactorForCinematicVideo`](videomaxzoomfactorforcinematicvideo.md) — Indicates the maximum zoom factor available for the [`videoZoomFactor`](../videozoomfactor.md) property when Cinematic Video capture is enabled on the device input.
- [`videoMinZoomFactorForCinematicVideo`](videominzoomfactorforcinematicvideo.md) — Indicates the minimum zoom factor available for the [`videoZoomFactor`](../videozoomfactor.md) property when Cinematic Video capture is enabled on the device input.
