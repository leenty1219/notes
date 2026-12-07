---
title: "cameraTemperature"
path: /documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/factors-swift.struct/cameratemperature
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/factors-swift.struct/cameratemperature
kind: property
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+"
---

# cameraTemperature

*Type Property*

The camera module is operating at an elevated temperature.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, tvOS 17.0+, visionOS 1.0+

```swift
static var cameraTemperature: AVCaptureDevice.SystemPressureState.Factors { get }
```

## See Also

### System pressure factors

- [`systemTemperature`](systemtemperature.md) — The entire system is under elevated thermal load.
- [`peakPower`](peakpower.md) — The system’s peak power requirements exceed the battery’s current capacity.
- [`depthModuleTemperature`](depthmoduletemperature.md) — The module capturing depth information is operating at an elevated temperature.
