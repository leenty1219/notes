---
title: "CHHapticDeviceCapability"
path: /documentation/corehaptics/chhapticdevicecapability
url: https://developer.apple.com/documentation/corehaptics/chhapticdevicecapability
kind: protocol
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticDeviceCapability

*Protocol*

A protocol that defines haptics and audio capabilities of a device.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
protocol CHHapticDeviceCapability
```

## Topics

### Determining Support for Haptics

- [`supportsAudio`](chhapticdevicecapability/supportsaudio.md) — A Boolean value that indicates whether the device supports audio event playback.
- [`supportsHaptics`](chhapticdevicecapability/supportshaptics.md) — A Boolean value that indicates whether the device supports haptic event playback.

### Determining Supported Parameters

- [`attributes(forDynamicParameter:)`](chhapticdevicecapability/attributes(fordynamicparameter_)~854579.md) — Requests the haptic device’s attributes for a dynamic parameter.
- [`attributes(forEventParameter:eventType:)`](chhapticdevicecapability/attributes(foreventparameter_eventtype_)~208c3d.md) — Returns the haptic device’s attributes for an event parameter.

## See Also

### Querying System Capabilities

- [`capabilitiesForHardware()`](chhapticengine/capabilitiesforhardware().md) — Returns a device capability object that describes the device’s haptic support and limitations.
- [`CHHapticParameterAttributes`](chhapticparameterattributes.md) — A protocol for providing default, mininum, and maximum values of a parameter.
- [`attributes(forDynamicParameter:)`](chhapticdevicecapability/attributes(fordynamicparameter_)~854579.md) — Requests the haptic device’s attributes for a dynamic parameter.
