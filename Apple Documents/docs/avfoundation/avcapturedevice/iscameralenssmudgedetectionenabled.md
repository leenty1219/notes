---
title: "isCameraLensSmudgeDetectionEnabled"
path: /documentation/avfoundation/avcapturedevice/iscameralenssmudgedetectionenabled
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/iscameralenssmudgedetectionenabled
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# isCameraLensSmudgeDetectionEnabled

*Instance Property*

Whether camera lens smudge detection is enabled.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var isCameraLensSmudgeDetectionEnabled: Bool { get }
```

## Discussion

You enable lens smudge detection by calling [`setCameraLensSmudgeDetectionEnabled(_:detectionInterval:)`](setcameralenssmudgedetectionenabled(__detectioninterval_)~2ac9fc.md). By default, this property is returns `false`.

## See Also

### Configuring lens smudge detection

- [`setCameraLensSmudgeDetectionEnabled(_:detectionInterval:)`](setcameralenssmudgedetectionenabled(__detectioninterval_)~2ac9fc.md) — Specify whether to enable camera lens smudge detection, and the interval time between each run of detections.
- [`cameraLensSmudgeDetectionInterval`](cameralenssmudgedetectioninterval.md) — The camera lens smudge detection interval.
- [`cameraLensSmudgeDetectionStatus`](cameralenssmudgedetectionstatus.md) — A value specifying the status of camera lens smudge detection.
- [`AVCaptureCameraLensSmudgeDetectionStatus`](../avcapturecameralenssmudgedetectionstatus.md) — Constants indicating the current camera lens smudge detection status.
