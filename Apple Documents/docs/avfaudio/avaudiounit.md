---
title: "AVAudioUnit"
path: /documentation/avfaudio/avaudiounit
url: https://developer.apple.com/documentation/avfaudio/avaudiounit
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+"
---

# AVAudioUnit

*Class*

A subclass of the audio node class that, processes audio either in real time or nonreal time, depending on the type of the audio unit.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+

```swift
class AVAudioUnit
```

## Topics

### Accessing the underlying Audio Unit

- [`withAudioUnit(_:)`](avaudiounit/withaudiounit(__)-66uo7~255661.md) — Provides scoped access to the audio unit’s AudioUnit
- [`withAudioUnit(_:)`](avaudiounit/withaudiounit(__)-6c2ze~76a18a.md) — Provides scoped access to the audio unit’s AudioUnit
- [`audioUnit`](avaudiounit/audiounit-5vuo0.md) *(deprecated)*
- [`audioUnit`](avaudiounit/audiounit-7dsac.md) *(deprecated)*

### Loading an audio preset file

- [`loadPreset(at:)`](avaudiounit/loadpreset(at_)~be4821.md) — Loads an audio unit using a specified preset.

### Creating an Audio Unit component

- [`instantiate(with:options:completionHandler:)`](avaudiounit/instantiate(with_options_completionhandler_)~3d469d.md) — Creates an instance of an audio unit component asynchronously and wraps it in an audio unit class.

### Getting Audio Unit values

- [`audioComponentDescription`](avaudiounit/audiocomponentdescription.md) — The audio component description that represents the underlying Core Audio audio unit.
- [`manufacturerName`](avaudiounit/manufacturername.md) — The name of the manufacturer of the audio unit.
- [`name`](avaudiounit/name.md) — The name of the audio unit.
- [`version`](avaudiounit/version.md) — The version number of the audio unit.

## Relationships

### Inherits From

- [`AVAudioNode`](avaudionode.md) — An object you use for audio generation, processing, or an I/O block.

### Inherited By

- [`AVAudioUnitEffect`](avaudiouniteffect.md) — An object that processes audio in real time.
- [`AVAudioUnitGenerator`](avaudiounitgenerator.md) — An object that generates audio output.
- [`AVAudioUnitMIDIInstrument`](avaudiounitmidiinstrument.md) — An object that represents music devices or remote instruments.
- [`AVAudioUnitTimeEffect`](avaudiounittimeeffect.md) — An object that processes audio in nonreal time.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Audio Unit setup

- [Creating an Audio Unit extension](creating-an-audio-unit-extension.md) — Build an extension by using an Xcode template.
