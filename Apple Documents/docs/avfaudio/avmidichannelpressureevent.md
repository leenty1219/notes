---
title: "AVMIDIChannelPressureEvent"
path: /documentation/avfaudio/avmidichannelpressureevent
url: https://developer.apple.com/documentation/avfaudio/avmidichannelpressureevent
kind: class
module: AVFAudio
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+"
---

# AVMIDIChannelPressureEvent

*Class*

An object that represents a MIDI channel pressure message.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+

```swift
class AVMIDIChannelPressureEvent
```

## Overview

The effect of this message depends on the [`AVMusicTrack`](avmusictrack.md) destination audio unit, and the capabilities of the destination’s loaded instrument.

## Topics

### Creating a pressure event

- [`init(channel:pressure:)`](avmidichannelpressureevent/init(channel_pressure_)~457a5c.md) — Creates a pressure event with a channel and pressure value.

### Configuring a pressure event

- [`pressure`](avmidichannelpressureevent/pressure.md) — The MIDI channel pressure.

## Relationships

### Inherits From

- [`AVMIDIChannelEvent`](avmidichannelevent.md) — A base class for all MIDI messages that operate on a single MIDI channel.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Handling MIDI channel events

- [`AVMIDIChannelEvent`](avmidichannelevent.md) — A base class for all MIDI messages that operate on a single MIDI channel.
- [`AVMIDIProgramChangeEvent`](avmidiprogramchangeevent.md) — An object that represents a MIDI program or patch change message.
- [`AVMIDIPolyPressureEvent`](avmidipolypressureevent.md) — An object that represents a MIDI poly or key pressure event.
- [`AVMIDIPitchBendEvent`](avmidipitchbendevent.md) — An object that represents a MIDI pitch bend message.
- [`AVMIDIControlChangeEvent`](avmidicontrolchangeevent.md) — An object that represents a MIDI control change message.
