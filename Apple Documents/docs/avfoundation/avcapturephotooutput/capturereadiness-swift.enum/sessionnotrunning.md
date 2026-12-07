---
title: "AVCapturePhotoOutput.CaptureReadiness.sessionNotRunning"
path: /documentation/avfoundation/avcapturephotooutput/capturereadiness-swift.enum/sessionnotrunning
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/capturereadiness-swift.enum/sessionnotrunning
kind: case
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# AVCapturePhotoOutput.CaptureReadiness.sessionNotRunning

*Case*

Indicates that the session isn’t running and the output isn’t ready to receive requests.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
case sessionNotRunning
```

## See Also

### Readiness states

- [`AVCapturePhotoOutput.CaptureReadiness.notReadyMomentarily`](notreadymomentarily.md) — Indicates that the output isn’t ready to receive requests, but may be ready shortly.
- [`AVCapturePhotoOutput.CaptureReadiness.notReadyWaitingForCapture`](notreadywaitingforcapture.md) — Indicates that the output isn’t ready to receive requests for a longer duration because it’s busy capturing.
- [`AVCapturePhotoOutput.CaptureReadiness.notReadyWaitingForProcessing`](notreadywaitingforprocessing.md) — Indicates that the output isn’t ready to receive requests for a longer duration because it’s busy processing.
- [`AVCapturePhotoOutput.CaptureReadiness.ready`](ready.md) — Indicates that the output is ready to receive new requests.
