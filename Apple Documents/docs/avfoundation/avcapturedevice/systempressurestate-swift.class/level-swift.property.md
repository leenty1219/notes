---
title: "level"
path: /documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/level-swift.property
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/level-swift.property
kind: property
module: AVFoundation
platforms: "iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# level

*Instance Property*

The overall level of performance constraints on the capture system.

**Availability:** iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
var level: AVCaptureDevice.SystemPressureState.Level { get }
```

## Discussion

Several aspects of OS and hardware status affect capture system performance and availability (see [`AVCaptureDevice.SystemPressureState.Factors`](factors-swift.struct.md)). The overall system pressure level represents the most critical of underlying factors.

## See Also

### Overall level

- [`AVCaptureDevice.SystemPressureState.Level`](level-swift.struct.md) — A structure that defines system pressure state levels.
