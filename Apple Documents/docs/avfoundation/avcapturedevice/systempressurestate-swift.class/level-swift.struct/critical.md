---
title: "critical"
path: /documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/level-swift.struct/critical
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/level-swift.struct/critical
kind: property
module: AVFoundation
platforms: "iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# critical

*Type Property*

System pressure is critically elevated.

**Availability:** iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
static let critical: AVCaptureDevice.SystemPressureState.Level
```

## Discussion

Capture quality and performance are significantly impacted. Reduce the frame rate until system pressure state improves.

## See Also

### System pressure levels

- [`nominal`](nominal.md) — A level that indicates the system pressure is normal and not under pressure.
- [`fair`](fair.md) — A level that indicates that system pressure is slightly elevated.
- [`serious`](serious.md) — A level that indicates that system pressure is highly elevated.
- [`shutdown`](shutdown.md) — System pressure is beyond critical, so the capture system has shut down.
