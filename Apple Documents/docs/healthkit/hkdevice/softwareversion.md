---
title: "softwareVersion"
path: /documentation/healthkit/hkdevice/softwareversion
url: https://developer.apple.com/documentation/healthkit/hkdevice/softwareversion
kind: property
module: HealthKit
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# softwareVersion

*Instance Property*

An arbitrary string representing the version of the software running on the device.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var softwareVersion: String? { get }
```

## See Also

### Accessing Data About a Device

- [`udiDeviceIdentifier`](udideviceidentifier.md) — The device identifier portion of the US Food and Drug Administration’s Unique Device Identifier (UDI).
- [`firmwareVersion`](firmwareversion.md) — An arbitrary string representing the current version of the firmware running on the device.
- [`hardwareVersion`](hardwareversion.md) — An arbitrary string representing the hardware version of the device.
- [`localIdentifier`](localidentifier.md) — An identifier that uniquely identifies the device object on the hardware running this code.
- [`manufacturer`](manufacturer.md) — A string representing the device’s manufacturer.
- [`model`](model.md) — A string representing the device’s model.
- [`name`](name.md) — The user-facing name for the device.
