---
title: "systemTemperature"
path: /documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/factors-swift.struct/systemtemperature
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/factors-swift.struct/systemtemperature
kind: property
module: AVFoundation
platforms: "iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# systemTemperature

*Type Property*

The entire system is under elevated thermal load.

**Availability:** iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
static var systemTemperature: AVCaptureDevice.SystemPressureState.Factors { get }
```

## See Also

### System pressure factors

- [`peakPower`](peakpower.md) — The system’s peak power requirements exceed the battery’s current capacity.
- [`depthModuleTemperature`](depthmoduletemperature.md) — The module capturing depth information is operating at an elevated temperature.
- [`cameraTemperature`](cameratemperature.md) — The camera module is operating at an elevated temperature.
