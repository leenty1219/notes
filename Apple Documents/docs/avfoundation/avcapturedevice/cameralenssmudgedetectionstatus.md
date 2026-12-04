---
title: "cameraLensSmudgeDetectionStatus"
path: /documentation/avfoundation/avcapturedevice/cameralenssmudgedetectionstatus
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/cameralenssmudgedetectionstatus
kind: property
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# cameraLensSmudgeDetectionStatus

*Instance Property*

A value specifying the status of camera lens smudge detection.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
var cameraLensSmudgeDetectionStatus: AVCaptureCameraLensSmudgeDetectionStatus { get }
```

## Discussion

During initial detection execution, [`cameraLensSmudgeDetectionStatus`](cameralenssmudgedetectionstatus.md) returns `AVCaptureCameraLensSmudgeDetectionStatusUnknown` until the detection result settles. Once a detection result is produced, [`cameraLensSmudgeDetectionStatus`](cameralenssmudgedetectionstatus.md) returns the most recent detection result. This property can be key-value observed.

## See Also

### Configuring lens smudge detection

- [`isCameraLensSmudgeDetectionEnabled`](iscameralenssmudgedetectionenabled.md) — Whether camera lens smudge detection is enabled.
- [`setCameraLensSmudgeDetectionEnabled(_:detectionInterval:)`](setcameralenssmudgedetectionenabled(__detectioninterval_)~2ac9fc.md) — Specify whether to enable camera lens smudge detection, and the interval time between each run of detections.
- [`cameraLensSmudgeDetectionInterval`](cameralenssmudgedetectioninterval.md) — The camera lens smudge detection interval.
- [`AVCaptureCameraLensSmudgeDetectionStatus`](../avcapturecameralenssmudgedetectionstatus.md) — Constants indicating the current camera lens smudge detection status.
