---
title: "nominal"
path: /documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/level-swift.struct/nominal
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/level-swift.struct/nominal
kind: property
module: AVFoundation
platforms: "iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# nominal

*Type Property*

A level that indicates the system pressure is normal and not under pressure.

**Availability:** iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
static let nominal: AVCaptureDevice.SystemPressureState.Level
```

## See Also

### System pressure levels

- [`fair`](fair.md) — A level that indicates that system pressure is slightly elevated.
- [`serious`](serious.md) — A level that indicates that system pressure is highly elevated.
- [`critical`](critical.md) — System pressure is critically elevated.
- [`shutdown`](shutdown.md) — System pressure is beyond critical, so the capture system has shut down.
