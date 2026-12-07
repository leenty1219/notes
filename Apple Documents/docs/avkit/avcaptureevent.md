---
title: "AVCaptureEvent"
path: /documentation/avkit/avcaptureevent
url: https://developer.apple.com/documentation/avkit/avcaptureevent
kind: class
module: AVKit
platforms: "iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+"
---

# AVCaptureEvent

*Class*

An object that describes a user interaction with a system hardware button.

**Availability:** iOS 17.2+, iPadOS 17.2+, Mac Catalyst 17.2+

```swift
class AVCaptureEvent
```

## Overview

Inspect a capture event’s [`phase`](avcaptureevent/phase.md) to determine whether the event begins, ends, or is in a canceled state.

## Topics

### Inspecting the event

- [`phase`](avcaptureevent/phase.md) — The current phase of a capture event.
- [`AVCaptureEventPhase`](avcaptureeventphase.md) — Constants that indicate the phase of a system capture event.

### Playing a sound

- [`shouldPlaySound`](avcaptureevent/shouldplaysound.md) — A Boolean value that indicates whether you must play a sound manually.
- [`play(_:)`](avcaptureevent/play(__)~cda039.md) — Plays the specified capture sound through AirPods.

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

### Capture events

- [`AVCaptureEventInteraction`](avcaptureeventinteraction.md) — An object that registers handlers to respond to capture events from system hardware buttons.
- [`AVCaptureEventSound`](avcaptureeventsound.md) — A sound object for a capture event.
