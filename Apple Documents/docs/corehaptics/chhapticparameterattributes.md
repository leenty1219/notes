---
title: "CHHapticParameterAttributes"
path: /documentation/corehaptics/chhapticparameterattributes
url: https://developer.apple.com/documentation/corehaptics/chhapticparameterattributes
kind: protocol
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticParameterAttributes

*Protocol*

A protocol for providing default, mininum, and maximum values of a parameter.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
protocol CHHapticParameterAttributes : NSObjectProtocol
```

## Topics

### Parameter Attributes

- [`defaultValue`](chhapticparameterattributes/defaultvalue.md) — The default value of the parameter value.
- [`minValue`](chhapticparameterattributes/minvalue.md) — The minimum value the parameter can take.
- [`maxValue`](chhapticparameterattributes/maxvalue.md) — The maximum value the parameter can take.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Querying System Capabilities

- [`capabilitiesForHardware()`](chhapticengine/capabilitiesforhardware().md) — Returns a device capability object that describes the device’s haptic support and limitations.
- [`CHHapticDeviceCapability`](chhapticdevicecapability.md) — A protocol that defines haptics and audio capabilities of a device.
- [`attributes(forDynamicParameter:)`](chhapticdevicecapability/attributes(fordynamicparameter_)~854579.md) — Requests the haptic device’s attributes for a dynamic parameter.
