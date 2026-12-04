---
title: "CHHapticEventParameter"
path: /documentation/corehaptics/chhapticeventparameter
url: https://developer.apple.com/documentation/corehaptics/chhapticeventparameter
kind: class
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticEventParameter

*Class*

A static parameter value that represents a single property of the haptic pattern.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
class CHHapticEventParameter
```

## Overview

Event parameters specify values for haptics associated with the event. For example, an intensity event parameter determines how intense the haptic feels when it fires. Event parameters are static; they don’t change over the course of the pattern. To change a parameter value after a haptic has started playing, use a [`CHHapticDynamicParameter`](chhapticdynamicparameter.md) to make an immediate change, or a [`CHHapticParameterCurve`](chhapticparametercurve.md) to transition smoothly.

![A rising blue line represents how a parameter curve changes the parameter’s value gradually over time, while an orange line shows how dynamic parameters change the parameter’s value immediately.](https://developer.apple.com/images/com.apple.corehaptics/media-3197279@2x.png)

When you send a dynamic parameter to the haptic pattern, its value changes immediately, at the specified time. When you send a parameter curve instead, the value changes gradually according to the type of curve you specified.

## Topics

### Creating an Event Parameter

- [`init(parameterID:value:)`](chhapticeventparameter/init(parameterid_value_)~c7ef5f.md) — Creates a haptic event parameter from its ID and value.
- [`CHHapticEvent.ParameterID`](chhapticevent/parameterid.md) — An identifier for an event parameter.

### Specifying an Event Parameter’s Value

- [`parameterID`](chhapticeventparameter/parameterid.md) — The haptic parameter ID indicating what type of parameter the current event represents.
- [`value`](chhapticeventparameter/value.md) — The value of the parameter.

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
- [`CHHapticDynamicParameter`](chhapticdynamicparameter.md) — A value that you send to a haptic pattern player to alter a property value during playback.
- [`CHHapticParameterCurve`](chhapticparametercurve.md) — A curve that you send to a haptic pattern player to alter a property value gradually during playback.
