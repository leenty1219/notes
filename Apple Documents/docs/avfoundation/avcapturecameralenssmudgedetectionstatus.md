---
title: "AVCaptureCameraLensSmudgeDetectionStatus"
path: /documentation/avfoundation/avcapturecameralenssmudgedetectionstatus
url: https://developer.apple.com/documentation/avfoundation/avcapturecameralenssmudgedetectionstatus
kind: enum
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+"
---

# AVCaptureCameraLensSmudgeDetectionStatus

*Enumeration*

Constants indicating the current camera lens smudge detection status.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+

```swift
enum AVCaptureCameraLensSmudgeDetectionStatus
```

## Topics

### Status values

- [`AVCaptureCameraLensSmudgeDetectionStatus.disabled`](avcapturecameralenssmudgedetectionstatus/disabled.md) — Indicates that the detection is not enabled.
- [`AVCaptureCameraLensSmudgeDetectionStatus.smudgeNotDetected`](avcapturecameralenssmudgedetectionstatus/smudgenotdetected.md) — Indicates that the most recent detection found no smudge on the camera lens.
- [`AVCaptureCameraLensSmudgeDetectionStatus.smudged`](avcapturecameralenssmudgedetectionstatus/smudged.md) — Indicates that the most recent detection found the camera lens to be smudged.
- [`AVCaptureCameraLensSmudgeDetectionStatus.unknown`](avcapturecameralenssmudgedetectionstatus/unknown.md) — Indicates that the detection result has not settled, commonly caused by excessive camera movement or the content of the scene.

### Initializers

- [`init(rawValue:)`](avcapturecameralenssmudgedetectionstatus/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Configuring lens smudge detection

- [`isCameraLensSmudgeDetectionEnabled`](avcapturedevice/iscameralenssmudgedetectionenabled.md) — Whether camera lens smudge detection is enabled.
- [`setCameraLensSmudgeDetectionEnabled(_:detectionInterval:)`](avcapturedevice/setcameralenssmudgedetectionenabled(__detectioninterval_)~2ac9fc.md) — Specify whether to enable camera lens smudge detection, and the interval time between each run of detections.
- [`cameraLensSmudgeDetectionInterval`](avcapturedevice/cameralenssmudgedetectioninterval.md) — The camera lens smudge detection interval.
- [`cameraLensSmudgeDetectionStatus`](avcapturedevice/cameralenssmudgedetectionstatus.md) — A value specifying the status of camera lens smudge detection.
