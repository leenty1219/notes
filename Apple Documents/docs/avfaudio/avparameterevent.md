---
title: "AVParameterEvent"
path: /documentation/avfaudio/avparameterevent
url: https://developer.apple.com/documentation/avfaudio/avparameterevent
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVParameterEvent

*Class*

An object that represents a parameter event on a music track’s destination.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class AVParameterEvent
```

## Overview

When you configure an audio unit as the destination for an [`AVMusicTrack`](avmusictrack.md) that contains this event, you can schedule and automate parameter changes.

When the track is playing as part of a sequence, the destination audio unit receives set-parameter messages whose values change smoothly along a linear ramp between each event’s beat location.

If you add an event to an empty, non-automation track, the track becomes an automation track.

## Topics

### Creating a parameter event

- [`init(parameterID:scope:element:value:)`](avparameterevent/init(parameterid_scope_element_value_)~1ff93c.md) — Creates an event with a parameter identifier, scope, element, and value for the parameter to set.

### Configuring a parameter event

- [`parameterID`](avparameterevent/parameterid.md) — The identifier of the parameter.
- [`scope`](avparameterevent/scope.md) — The audio unit scope for the parameter.
- [`element`](avparameterevent/element.md) — The element index in the scope.
- [`value`](avparameterevent/value.md) — The value of the parameter to set.

## Relationships

### Inherits From

- [`AVMusicEvent`](avmusicevent.md) — A base class for the events you associate with a music track.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Handling music events

- [`AVMusicEvent`](avmusicevent.md) — A base class for the events you associate with a music track.
- [`AVMusicUserEvent`](avmusicuserevent.md) — An object that represents a custom user message.
- [`AVAUPresetEvent`](avaupresetevent.md) — An object that represents a preset load and change on the music track’s destination audio unit.
- [`AVExtendedTempoEvent`](avextendedtempoevent.md) — An object that represents a tempo change to a specific beats-per-minute value.
- [`AVExtendedNoteOnEvent`](avextendednoteonevent.md) — An object that represents a custom extension of a MIDI note on event.
