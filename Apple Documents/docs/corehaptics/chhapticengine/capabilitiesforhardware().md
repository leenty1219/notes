---
title: "capabilitiesForHardware()"
path: /documentation/corehaptics/chhapticengine/capabilitiesforhardware()
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/capabilitiesforhardware()
kind: method
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# capabilitiesForHardware()

*Type Method*

Returns a device capability object that describes the device’s haptic support and limitations.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
class func capabilitiesForHardware() -> any CHHapticDeviceCapability
```

## See Also

### Querying System Capabilities

- [`CHHapticDeviceCapability`](../chhapticdevicecapability.md) — A protocol that defines haptics and audio capabilities of a device.
- [`CHHapticParameterAttributes`](../chhapticparameterattributes.md) — A protocol for providing default, mininum, and maximum values of a parameter.
- [`attributes(forDynamicParameter:)`](../chhapticdevicecapability/attributes(fordynamicparameter_)~854579.md) — Requests the haptic device’s attributes for a dynamic parameter.
