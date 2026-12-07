---
title: "attributes(forDynamicParameter:)"
path: /documentation/corehaptics/chhapticdevicecapability/attributes(fordynamicparameter:)
url: https://developer.apple.com/documentation/corehaptics/chhapticdevicecapability/attributes(fordynamicparameter:)
kind: method
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# attributes(forDynamicParameter:)

*Instance Method*

Requests the haptic device’s attributes for a dynamic parameter.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func attributes(forDynamicParameter inParameter: CHHapticDynamicParameter.ID) throws -> any CHHapticParameterAttributes
```

## Parameters

- `inParameter`: The dynamic parameter ID whose attributes you seek.

## Return Value

The haptic device’s attributes for the given dynamic parameter ID.

## See Also

### Querying System Capabilities

- [`capabilitiesForHardware()`](../chhapticengine/capabilitiesforhardware().md) — Returns a device capability object that describes the device’s haptic support and limitations.
- [`CHHapticDeviceCapability`](../chhapticdevicecapability.md) — A protocol that defines haptics and audio capabilities of a device.
- [`CHHapticParameterAttributes`](../chhapticparameterattributes.md) — A protocol for providing default, mininum, and maximum values of a parameter.
