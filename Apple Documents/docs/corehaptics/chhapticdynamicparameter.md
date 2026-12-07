---
title: "CHHapticDynamicParameter"
path: /documentation/corehaptics/chhapticdynamicparameter
url: https://developer.apple.com/documentation/corehaptics/chhapticdynamicparameter
kind: class
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticDynamicParameter

*Class*

A value that you send to a haptic pattern player to alter a property value during playback.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
class CHHapticDynamicParameter
```

## Overview

Dynamic parameters change their associated event parameters at specific times. When you send a dynamic parameter to a haptic pattern player, the value associated with the parameter changes abruptly at the specified time, across all events in the pattern. To precipitate a gradual change, use a [`CHHapticParameterCurve`](chhapticparametercurve.md) object.

For haptic intensity and audio volume, the final property value is equal to the original event parameter value multiplied by the dynamic parameter value. For all other parameters, the final property value is equal to the dynamic parameter value added to the original event parameter value. In both cases, the resulting value is limited to the range with minimum and maximum values corresponding to the specified event parameter.

## Topics

### Creating a Dynamic Parameter

- [`init(parameterID:value:relativeTime:)`](chhapticdynamicparameter/init(parameterid_value_relativetime_)~604065.md) — Creates a dynamic parameter from its ID, value, and start time.
- [`CHHapticDynamicParameter.ID`](chhapticdynamicparameter/id.md) — The identifier that reveals the type of property associated with a dynamic parameter.

### Specifying a Dynamic Parameter’s Value

- [`parameterID`](chhapticdynamicparameter/parameterid.md) — The dynamic parameter ID defining the type of parameter being modified.
- [`relativeTime`](chhapticdynamicparameter/relativetime.md) — The time at which this dynamic parameter is applied, relative to the start time of the pattern.
- [`value`](chhapticdynamicparameter/value.md) — The value of the dynamic parameter.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Programmatic haptics

- [Delivering Rich App Experiences with Haptics](delivering-rich-app-experiences-with-haptics.md) — Enhance your app’s experience by incorporating haptic and sound feedback into key interactive moments.
- [Playing Collision-Based Haptic Patterns](playing-collision-based-haptic-patterns.md) — Play a custom haptic pattern whose strength depends on an object’s collision speed.
- [Updating Continuous and Transient Haptic Parameters in Real Time](updating-continuous-and-transient-haptic-parameters-in-real-time.md) — Generate continuous and transient haptic patterns in response to user touch.
- [`CHHapticEvent`](chhapticevent.md) — An object that describes a single haptic or audio event.
- [`CHHapticEventParameter`](chhapticeventparameter.md) — A static parameter value that represents a single property of the haptic pattern.
- [`CHHapticParameterCurve`](chhapticparametercurve.md) — A curve that you send to a haptic pattern player to alter a property value gradually during playback.
