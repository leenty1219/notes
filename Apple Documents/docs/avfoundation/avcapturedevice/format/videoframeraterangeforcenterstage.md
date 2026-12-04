---
title: "videoFrameRateRangeForCenterStage"
path: /documentation/avfoundation/avcapturedevice/format/videoframeraterangeforcenterstage
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/videoframeraterangeforcenterstage
kind: property
module: AVFoundation
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 12.3+, tvOS 17.0+"
---

# videoFrameRateRangeForCenterStage

*Instance Property*

The range of frame rates available when Center Stage is active.

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 12.3+, tvOS 17.0+

```swift
var videoFrameRateRangeForCenterStage: AVFrameRateRange? { get }
```

## Discussion

Devices may support a limited frame rate range when Center Stage is active. The value is `nil` if the device doesn’t support Center Stage.

## See Also

### Determining Center Stage support

- [`isCenterStageSupported`](iscenterstagesupported.md) — A Boolean value that indicates whether the format supports Center Stage.
- [`videoMinZoomFactorForCenterStage`](videominzoomfactorforcenterstage.md) — The minimum zoom factor available when Center Stage is active.
- [`videoMaxZoomFactorForCenterStage`](videomaxzoomfactorforcenterstage.md) — The maximum zoom factor available when Center Stage is active.
