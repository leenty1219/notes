---
title: "AVCaptureReactionEffectState"
path: /documentation/avfoundation/avcapturereactioneffectstate
url: https://developer.apple.com/documentation/avfoundation/avcapturereactioneffectstate
kind: class
module: AVFoundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+"
---

# AVCaptureReactionEffectState

*Class*

An object that reports the state of a reaction effect performed on a capture device.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+

```swift
class AVCaptureReactionEffectState
```

## Overview

Obtain an instance of this class by querying a capture device’s [`reactionEffectsInProgress`](avcapturedevice/reactioneffectsinprogress.md) property. The system adds new entries to this array when you call [`performEffect(for:)`](avcapturedevice/performeffect(for_)~9af4b2.md) or by gesture detection in the capture stream when the value of [`reactionEffectGesturesEnabled`](avcapturedevice/reactioneffectgesturesenabled.md) is [`true`](../swift/true.md).

The system renders the effect before providing frames to your app, and these status objects let you know when it performs the effect.

## Topics

### Configuring the effect state

- [`reactionType`](avcapturereactioneffectstate/reactiontype.md) — The type of reaction.
- [`AVCaptureReactionType`](avcapturereactiontype.md) — Constants that indicate the type of reaction that an effect can perform.
- [`startTime`](avcapturereactioneffectstate/starttime.md) — The presentation time of the first frame where the system renders the effect.
- [`endTime`](avcapturereactioneffectstate/endtime.md) — The presentation time of the first frame following the end of a reaction effect.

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

### Performing reaction effects

- [`reactionEffectsEnabled`](avcapturedevice/reactioneffectsenabled.md) — A Boolean value that indicates whether the app supports performing reaction effects.
- [`canPerformReactionEffects`](avcapturedevice/canperformreactioneffects.md) — A Boolean value that indicates whether you can perform reaction effects on a capture device.
- [`availableReactionTypes`](avcapturedevice/availablereactiontypes.md) — A set of reactions types that a device supports performing.
- [`reactionEffectGesturesEnabled`](avcapturedevice/reactioneffectgesturesenabled.md) — A Boolean value that indicates whether gesture detection triggers reaction effects on the video stream.
- [`performEffect(for:)`](avcapturedevice/performeffect(for_)~9af4b2.md) — Performs the specified reaction type on the video stream.
- [`reactionEffectsInProgress`](avcapturedevice/reactioneffectsinprogress.md) — An array of reaction effects that the device is currently performing, sorted by timestamp.
