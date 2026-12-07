---
title: "AVCapturePhotoOutput.CaptureReadiness.notReadyWaitingForCapture"
path: /documentation/avfoundation/avcapturephotooutput/capturereadiness-swift.enum/notreadywaitingforcapture
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/capturereadiness-swift.enum/notreadywaitingforcapture
kind: case
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# AVCapturePhotoOutput.CaptureReadiness.notReadyWaitingForCapture

*Case*

Indicates that the output isn’t ready to receive requests for a longer duration because it’s busy capturing.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
case notReadyWaitingForCapture
```

## See Also

### Readiness states

- [`AVCapturePhotoOutput.CaptureReadiness.sessionNotRunning`](sessionnotrunning.md) — Indicates that the session isn’t running and the output isn’t ready to receive requests.
- [`AVCapturePhotoOutput.CaptureReadiness.notReadyMomentarily`](notreadymomentarily.md) — Indicates that the output isn’t ready to receive requests, but may be ready shortly.
- [`AVCapturePhotoOutput.CaptureReadiness.notReadyWaitingForProcessing`](notreadywaitingforprocessing.md) — Indicates that the output isn’t ready to receive requests for a longer duration because it’s busy processing.
- [`AVCapturePhotoOutput.CaptureReadiness.ready`](ready.md) — Indicates that the output is ready to receive new requests.
