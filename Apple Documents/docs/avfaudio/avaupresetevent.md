---
title: "AVAUPresetEvent"
path: /documentation/avfaudio/avaupresetevent
url: https://developer.apple.com/documentation/avfaudio/avaupresetevent
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVAUPresetEvent

*Class*

An object that represents a preset load and change on the music track’s destination audio unit.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class AVAUPresetEvent
```

## Topics

### Creating a preset event

- [`init(scope:element:dictionary:)`](avaupresetevent/init(scope_element_dictionary_)~45768e.md) — Creates an event with the scope, element, and dictionary for the preset.

### Configuring a preset event

- [`scope`](avaupresetevent/scope.md) — The audio unit scope.
- [`element`](avaupresetevent/element.md) — The element index in the scope.
- [`presetDictionary`](avaupresetevent/presetdictionary.md) — The dictionary that contains the preset.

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
- [`AVParameterEvent`](avparameterevent.md) — An object that represents a parameter event on a music track’s destination.
- [`AVExtendedTempoEvent`](avextendedtempoevent.md) — An object that represents a tempo change to a specific beats-per-minute value.
- [`AVExtendedNoteOnEvent`](avextendednoteonevent.md) — An object that represents a custom extension of a MIDI note on event.
