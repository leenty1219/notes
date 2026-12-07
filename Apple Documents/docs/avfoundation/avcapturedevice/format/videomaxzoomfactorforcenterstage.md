---
title: "videoMaxZoomFactorForCenterStage"
path: /documentation/avfoundation/avcapturedevice/format/videomaxzoomfactorforcenterstage
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/format/videomaxzoomfactorforcenterstage
kind: property
module: AVFoundation
platforms: "iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 12.3+, tvOS 17.0+"
---

# videoMaxZoomFactorForCenterStage

*Instance Property*

The maximum zoom factor available when Center Stage is active.

**Availability:** iOS 14.5+, iPadOS 14.5+, Mac Catalyst 14.5+, macOS 12.3+, tvOS 17.0+

```swift
var videoMaxZoomFactorForCenterStage: CGFloat { get }
```

## Discussion

Devices support a limited zoom range when Center Stage is active. If the device doesn’t support Center Stage, the value is [`videoMaxZoomFactor`](videomaxzoomfactor.md).

## See Also

### Determining Center Stage support

- [`isCenterStageSupported`](iscenterstagesupported.md) — A Boolean value that indicates whether the format supports Center Stage.
- [`videoFrameRateRangeForCenterStage`](videoframeraterangeforcenterstage.md) — The range of frame rates available when Center Stage is active.
- [`videoMinZoomFactorForCenterStage`](videominzoomfactorforcenterstage.md) — The minimum zoom factor available when Center Stage is active.
