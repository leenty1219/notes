---
title: "AVCapturePhotoOutput.CaptureReadiness.notReadyWaitingForProcessing"
path: /documentation/avfoundation/avcapturephotooutput/capturereadiness-swift.enum/notreadywaitingforprocessing
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/capturereadiness-swift.enum/notreadywaitingforprocessing
kind: case
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# AVCapturePhotoOutput.CaptureReadiness.notReadyWaitingForProcessing

*Case*

Indicates that the output isn’t ready to receive requests for a longer duration because it’s busy processing.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
case notReadyWaitingForProcessing
```

## See Also

### Readiness states

- [`AVCapturePhotoOutput.CaptureReadiness.sessionNotRunning`](sessionnotrunning.md) — Indicates that the session isn’t running and the output isn’t ready to receive requests.
- [`AVCapturePhotoOutput.CaptureReadiness.notReadyMomentarily`](notreadymomentarily.md) — Indicates that the output isn’t ready to receive requests, but may be ready shortly.
- [`AVCapturePhotoOutput.CaptureReadiness.notReadyWaitingForCapture`](notreadywaitingforcapture.md) — Indicates that the output isn’t ready to receive requests for a longer duration because it’s busy capturing.
- [`AVCapturePhotoOutput.CaptureReadiness.ready`](ready.md) — Indicates that the output is ready to receive new requests.
