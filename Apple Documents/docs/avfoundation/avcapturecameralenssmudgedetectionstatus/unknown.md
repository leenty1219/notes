---
title: "AVCaptureCameraLensSmudgeDetectionStatus.unknown"
path: /documentation/avfoundation/avcapturecameralenssmudgedetectionstatus/unknown
url: https://developer.apple.com/documentation/avfoundation/avcapturecameralenssmudgedetectionstatus/unknown
kind: case
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVCaptureCameraLensSmudgeDetectionStatus.unknown

*Case*

Indicates that the detection result has not settled, commonly caused by excessive camera movement or the content of the scene.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
case unknown
```

## See Also

### Status values

- [`AVCaptureCameraLensSmudgeDetectionStatus.disabled`](disabled.md) — Indicates that the detection is not enabled.
- [`AVCaptureCameraLensSmudgeDetectionStatus.smudgeNotDetected`](smudgenotdetected.md) — Indicates that the most recent detection found no smudge on the camera lens.
- [`AVCaptureCameraLensSmudgeDetectionStatus.smudged`](smudged.md) — Indicates that the most recent detection found the camera lens to be smudged.
