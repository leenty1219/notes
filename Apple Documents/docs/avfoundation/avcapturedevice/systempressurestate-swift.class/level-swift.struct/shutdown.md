---
title: "shutdown"
path: /documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/level-swift.struct/shutdown
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/level-swift.struct/shutdown
kind: property
module: AVFoundation
platforms: "iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# shutdown

*Type Property*

System pressure is beyond critical, so the capture system has shut down.

**Availability:** iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
static let shutdown: AVCaptureDevice.SystemPressureState.Level
```

## Discussion

When system pressure reaches this level, the capture system automatically shuts down, causing a session interruption. Use the [`AVCaptureSessionInterruptionSystemPressureStateKey`](../../../avcapturesessioninterruptionsystempressurestatekey.md) in the interruption notification’s [`userInfo`](../../../../foundation/notification/userinfo.md) dictionary to find details about the system pressure factors causing the interruption.

## See Also

### System pressure levels

- [`nominal`](nominal.md) — A level that indicates the system pressure is normal and not under pressure.
- [`fair`](fair.md) — A level that indicates that system pressure is slightly elevated.
- [`serious`](serious.md) — A level that indicates that system pressure is highly elevated.
- [`critical`](critical.md) — System pressure is critically elevated.
