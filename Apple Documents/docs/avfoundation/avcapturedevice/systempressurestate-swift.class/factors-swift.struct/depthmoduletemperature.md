---
title: "depthModuleTemperature"
path: /documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/factors-swift.struct/depthmoduletemperature
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/systempressurestate-swift.class/factors-swift.struct/depthmoduletemperature
kind: property
module: AVFoundation
platforms: "iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+"
---

# depthModuleTemperature

*Type Property*

The module capturing depth information is operating at an elevated temperature.

**Availability:** iOS 11.1+, iPadOS 11.1+, Mac Catalyst 14.0+, tvOS 17.0+, visionOS 1.0+

```swift
static var depthModuleTemperature: AVCaptureDevice.SystemPressureState.Factors { get }
```

## Discussion

As system pressure increases, depth quality may become degraded. To reduce system pressure from this factor, reduce depth capture frame rate.

This factor applies only to [`builtInTrueDepthCamera`](../../devicetype-swift.struct/builtintruedepthcamera.md) devices.

## See Also

### System pressure factors

- [`systemTemperature`](systemtemperature.md) — The entire system is under elevated thermal load.
- [`peakPower`](peakpower.md) — The system’s peak power requirements exceed the battery’s current capacity.
- [`cameraTemperature`](cameratemperature.md) — The camera module is operating at an elevated temperature.
