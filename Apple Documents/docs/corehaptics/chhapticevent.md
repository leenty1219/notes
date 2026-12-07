---
title: "CHHapticEvent"
path: /documentation/corehaptics/chhapticevent
url: https://developer.apple.com/documentation/corehaptics/chhapticevent
kind: class
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# CHHapticEvent

*Class*

An object that describes a single haptic or audio event.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
class CHHapticEvent
```

## Overview

Each event represents a single haptic or audio signal. The event [`type`](chhapticevent/type.md) determines whether it’s audio or haptic. Use a [`CHHapticPatternPlayer`](chhapticpatternplayer.md) object obtained through [`CHHapticEngine`](chhapticengine.md) factory methods to play events. Haptic events can be transient or continuous. Transient haptic patterns are brief impulses that occur at a specific point in time, such as the haptic feedback you feel from swiping through a picker or toggling a switch. Continuous haptic patterns, like the vibration from a ringtone, take the form of lengthier feedback over a period of time.

In the following graphic, transient haptic patterns on the left trigger at a specific time with a specific intensity. Continuous haptic patterns on the right sustain the haptic feedback over a specific duration of time, such as three seconds.

![A transient haptic pattern on the left, and a continuous haptic pattern on the right.](https://developer.apple.com/images/com.apple.corehaptics/media-3235483@2x.png)

Specify when an event begins by setting its [`relativeTime`](chhapticevent/relativetime.md) property. Specify the length of the event by setting its [`duration`](chhapticevent/duration.md) property. Set optional parameters to customize event properties. For example, you can specify the intensity of a haptic event by creating an event parameter with ID [`hapticIntensity`](chhapticevent/parameterid/hapticintensity.md).

## Topics

### Categorizing Haptic Events

- [`type`](chhapticevent/type.md) — The type of the haptic event.
- [`CHHapticEvent.EventType`](chhapticevent/eventtype.md) — The types of audio and haptic event waveforms.

### Creating Haptic Events

- [`init(audioResourceID:parameters:relativeTime:)`](chhapticevent/init(audioresourceid_parameters_relativetime_)~2b4197.md) — Initializes a haptic event from a previously loaded audio resource, specifying event parameters and start time.
- [`init(audioResourceID:parameters:relativeTime:duration:)`](chhapticevent/init(audioresourceid_parameters_relativetime_duration_)~1e2022.md) — Initializes a haptic event from a previously loaded audio resource, specifying event parameters, start time, and duration.
- [`init(eventType:parameters:relativeTime:)`](chhapticevent/init(eventtype_parameters_relativetime_)~3941c7.md) — Initializes a haptic event of the specified type, parameters, and start time.
- [`init(eventType:parameters:relativeTime:duration:)`](chhapticevent/init(eventtype_parameters_relativetime_duration_)~f23911.md) — Initializes a haptic event of the specified type, parameters, start time, and duration.

### Configuring Haptic Events

- [`eventParameters`](chhapticevent/eventparameters.md) — An array of event parameters, possibly empty.
- [`CHHapticEvent.ParameterID`](chhapticevent/parameterid.md) — An identifier for an event parameter.
- [`relativeTime`](chhapticevent/relativetime.md) — The start time of the event, relative to other events in the same pattern.
- [`duration`](chhapticevent/duration.md) — The duration of the haptic event.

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
- [`CHHapticEventParameter`](chhapticeventparameter.md) — A static parameter value that represents a single property of the haptic pattern.
- [`CHHapticDynamicParameter`](chhapticdynamicparameter.md) — A value that you send to a haptic pattern player to alter a property value during playback.
- [`CHHapticParameterCurve`](chhapticparametercurve.md) — A curve that you send to a haptic pattern player to alter a property value gradually during playback.
