---
title: "peakPower"
path: /documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/factors-swift.struct/peakpower
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/factors-swift.struct/peakpower
kind: property
module: AVFoundation
platforms: "iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# peakPower

*Type Property*

The system’s peak power requirements exceed the battery’s current capacity.

**Availability:** iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
static var peakPower: AVCaptureDevice.SystemPressureState.Factors { get }
```

## Discussion

Devices with chemically aged batteries are less able to respond to rapid increases in total power usage (CPU and GPU usage, I/O, camera systems, radios, etc). When a device detects such conditions, the system may limit capture sperformance to prevent an unexpected device shutdown.

## See Also

### System pressure factors

- [`systemTemperature`](systemtemperature.md) — The entire system is under elevated thermal load.
- [`depthModuleTemperature`](depthmoduletemperature.md) — The module capturing depth information is operating at an elevated temperature.
- [`cameraTemperature`](cameratemperature.md) — The camera module is operating at an elevated temperature.
