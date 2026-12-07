---
title: "AVCapturePhotoOutput.CaptureReadiness.ready"
path: /documentation/avfoundation/avcapturephotooutput/capturereadiness-swift.enum/ready
url: https://developer.apple.com/documentation/avfoundation/avcapturephotooutput/capturereadiness-swift.enum/ready
kind: case
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# AVCapturePhotoOutput.CaptureReadiness.ready

*Case*

Indicates that the output is ready to receive new requests.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
case ready
```

## See Also

### Readiness states

- [`AVCapturePhotoOutput.CaptureReadiness.sessionNotRunning`](sessionnotrunning.md) — Indicates that the session isn’t running and the output isn’t ready to receive requests.
- [`AVCapturePhotoOutput.CaptureReadiness.notReadyMomentarily`](notreadymomentarily.md) — Indicates that the output isn’t ready to receive requests, but may be ready shortly.
- [`AVCapturePhotoOutput.CaptureReadiness.notReadyWaitingForCapture`](notreadywaitingforcapture.md) — Indicates that the output isn’t ready to receive requests for a longer duration because it’s busy capturing.
- [`AVCapturePhotoOutput.CaptureReadiness.notReadyWaitingForProcessing`](notreadywaitingforprocessing.md) — Indicates that the output isn’t ready to receive requests for a longer duration because it’s busy processing.
