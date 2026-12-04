---
title: "AVCaptureCameraLensSmudgeDetectionStatus.disabled"
path: /documentation/avfoundation/avcapturecameralenssmudgedetectionstatus/disabled
url: https://developer.apple.com/documentation/avfoundation/avcapturecameralenssmudgedetectionstatus/disabled
kind: case
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVCaptureCameraLensSmudgeDetectionStatus.disabled

*Case*

Indicates that the detection is not enabled.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
case disabled
```

## See Also

### Status values

- [`AVCaptureCameraLensSmudgeDetectionStatus.smudgeNotDetected`](smudgenotdetected.md) — Indicates that the most recent detection found no smudge on the camera lens.
- [`AVCaptureCameraLensSmudgeDetectionStatus.smudged`](smudged.md) — Indicates that the most recent detection found the camera lens to be smudged.
- [`AVCaptureCameraLensSmudgeDetectionStatus.unknown`](unknown.md) — Indicates that the detection result has not settled, commonly caused by excessive camera movement or the content of the scene.
