---
title: "AVMusicUserEvent"
path: /documentation/avfaudio/avmusicuserevent
url: https://developer.apple.com/documentation/avfaudio/avmusicuserevent
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVMusicUserEvent

*Class*

An object that represents a custom user message.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class AVMusicUserEvent
```

## Overview

When playback of an [`AVMusicTrack`](avmusictrack.md) reaches this event, the system calls the track’s callback. You can’t modify the size and contents of an [`AVMusicUserEvent`](avmusicuserevent.md) once you create it.

## Topics

### Creating a user event

- [`init(data:)`](avmusicuserevent/init(data_)~bd64cf.md) — Creates a user event with the data you specify.

### Inspecting a user event

- [`sizeInBytes`](avmusicuserevent/sizeinbytes.md) — The size of the data that the user event represents.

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
- [`AVParameterEvent`](avparameterevent.md) — An object that represents a parameter event on a music track’s destination.
- [`AVAUPresetEvent`](avaupresetevent.md) — An object that represents a preset load and change on the music track’s destination audio unit.
- [`AVExtendedTempoEvent`](avextendedtempoevent.md) — An object that represents a tempo change to a specific beats-per-minute value.
- [`AVExtendedNoteOnEvent`](avextendednoteonevent.md) — An object that represents a custom extension of a MIDI note on event.
