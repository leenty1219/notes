---
title: "serious"
path: /documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/level-swift.struct/serious
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/level-swift.struct/serious
kind: property
module: AVFoundation
platforms: "iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# serious

*Type Property*

A level that indicates that system pressure is highly elevated.

**Availability:** iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
static let serious: AVCaptureDevice.SystemPressureState.Level
```

## Discussion

System pressures may impact capture performance. Consider limiting the frame rate until system pressure state improves.

## See Also

### System pressure levels

- [`nominal`](nominal.md) — A level that indicates the system pressure is normal and not under pressure.
- [`fair`](fair.md) — A level that indicates that system pressure is slightly elevated.
- [`critical`](critical.md) — System pressure is critically elevated.
- [`shutdown`](shutdown.md) — System pressure is beyond critical, so the capture system has shut down.
