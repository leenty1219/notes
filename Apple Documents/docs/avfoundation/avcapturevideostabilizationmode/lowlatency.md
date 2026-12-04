---
title: "AVCaptureVideoStabilizationMode.lowLatency"
path: /documentation/avfoundation/avcapturevideostabilizationmode/lowlatency
url: https://developer.apple.com/documentation/avfoundation/avcapturevideostabilizationmode/lowlatency
kind: case
module: AVFoundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# AVCaptureVideoStabilizationMode.lowLatency

*Case*

Indicates that video should be stabilized using the low latency stabilization algorithm. Low Latency stabilization has a reduced field of view. Enabling low latency stabilization introduces no additional latency into the video capture pipeline.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
case lowLatency
```

## See Also

### Stabilization modes

- [`AVCaptureVideoStabilizationMode.off`](off.md) — A mode that doesn’t stabilize video capture.
- [`AVCaptureVideoStabilizationMode.standard`](standard.md) — A mode that uses the standard algorithm.
- [`AVCaptureVideoStabilizationMode.cinematic`](cinematic.md) — A mode that uses the cinematic stabilization algorithm.
- [`AVCaptureVideoStabilizationMode.cinematicExtended`](cinematicextended.md) — A mode that uses the extended cinematic stabilization algorithm.
- [`AVCaptureVideoStabilizationMode.previewOptimized`](previewoptimized.md) — A mode that uses the preview optimized stabilization algorithm.
- [`AVCaptureVideoStabilizationMode.cinematicExtendedEnhanced`](cinematicextendedenhanced.md) — A mode that stabilizes video using the enhanced extended cinematic stabilization algorithm.
- [`AVCaptureVideoStabilizationMode.auto`](auto.md) — A mode that indicates the system chooses the most appropriate video stabilization mode for the device and format.
