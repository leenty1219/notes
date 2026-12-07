---
title: "AVCaptureDevice.PrimaryConstituentDeviceSwitchingBehavior.unsupported"
path: /documentation/avfoundation/avcapturedevice/primaryconstituentdeviceswitchingbehavior-swift.enum/unsupported
url: https://developer.apple.com/documentation/avfoundation/avcapturedevice/primaryconstituentdeviceswitchingbehavior-swift.enum/unsupported
kind: case
module: AVFoundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+"
---

# AVCaptureDevice.PrimaryConstituentDeviceSwitchingBehavior.unsupported

*Case*

The device doesn’t support constituent device switching.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 17.0+

```swift
case unsupported
```

## Discussion

Switching cameras isn’t supported on devices that don’t have more than one constituent device.

## See Also

### Switching behaviors

- [`AVCaptureDevice.PrimaryConstituentDeviceSwitchingBehavior.auto`](auto.md) — The device automatically selects the best camera for the current scene.
- [`AVCaptureDevice.PrimaryConstituentDeviceSwitchingBehavior.restricted`](restricted.md) — The device restricts fallback camera selection to certain conditions.
- [`AVCaptureDevice.PrimaryConstituentDeviceSwitchingBehavior.locked`](locked.md) — The device locks camera switching to the active primary constituent device.
