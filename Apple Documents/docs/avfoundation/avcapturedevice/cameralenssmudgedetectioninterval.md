---
title: "cameraLensSmudgeDetectionInterval"
path: /documentation/avfoundation/avcapturedevice/cameralenssmudgedetectioninterval
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/cameralenssmudgedetectioninterval
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# cameraLensSmudgeDetectionInterval

*Instance Property*

The camera lens smudge detection interval.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var cameraLensSmudgeDetectionInterval: CMTime { get }
```

## Discussion

[`cameraLensSmudgeDetectionInterval`](cameralenssmudgedetectioninterval.md) is set by calling [`setCameraLensSmudgeDetectionEnabled(_:detectionInterval:)`](setcameralenssmudgedetectionenabled(__detectioninterval_)~2ac9fc.md). By default, this property returns `kCMTimeInvalid`.

## See Also

### Configuring lens smudge detection

- [`isCameraLensSmudgeDetectionEnabled`](iscameralenssmudgedetectionenabled.md) — Whether camera lens smudge detection is enabled.
- [`setCameraLensSmudgeDetectionEnabled(_:detectionInterval:)`](setcameralenssmudgedetectionenabled(__detectioninterval_)~2ac9fc.md) — Specify whether to enable camera lens smudge detection, and the interval time between each run of detections.
- [`cameraLensSmudgeDetectionStatus`](cameralenssmudgedetectionstatus.md) — A value specifying the status of camera lens smudge detection.
- [`AVCaptureCameraLensSmudgeDetectionStatus`](../avcapturecameralenssmudgedetectionstatus.md) — Constants indicating the current camera lens smudge detection status.
