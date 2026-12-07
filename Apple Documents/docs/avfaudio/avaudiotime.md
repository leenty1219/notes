---
title: "AVAudioTime"
path: /documentation/avfaudio/avaudiotime
url: https://developer.apple.com/documentation/avfaudio/avaudiotime
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioTime

*Class*

An object you use to represent a moment in time.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioTime
```

## Overview

The `AVAudioTime` object represents a single moment in time in two ways:

- As host time, using the system’s basic clock with `mach_absolute_time()`
- As audio samples at a particular sample rate

A single `AVAudioTime` instance contains either or both representations, meaning it might represent only a sample time, a host time, or both.

Instances of this class are immutable.

## Topics

### Creating an audio time instance

- [`init(audioTimeStamp:sampleRate:)`](avaudiotime/init(audiotimestamp_samplerate_)~047737.md) — Creates an audio time object with the specified timestamp and sample rate.
- [`init(hostTime:)`](avaudiotime/init(hosttime_)~58c33d.md) — Creates an audio time object with the specified host time.
- [`init(hostTime:sampleTime:atRate:)`](avaudiotime/init(hosttime_sampletime_atrate_)~409dce.md) — Creates an audio time object with the specified host time, sample time, and sample rate.
- [`init(sampleTime:atRate:)`](avaudiotime/init(sampletime_atrate_)~d02322.md) — Creates an audio time object with the specified timestamp and sample rate.
- [`extrapolateTime(fromAnchor:)`](avaudiotime/extrapolatetime(fromanchor_)~55bbf2.md) — Creates an audio time object by converting between host time and sample time.

### Manipulating host time

- [`hostTime`](avaudiotime/hosttime.md) — The host time.
- [`isHostTimeValid`](avaudiotime/ishosttimevalid.md) — A Boolean value that indicates whether the host time value is valid.
- [`hostTime(forSeconds:)`](avaudiotime/hosttime(forseconds_)~b1be7c.md) — Converts seconds to host time.
- [`seconds(forHostTime:)`](avaudiotime/seconds(forhosttime_)~0898b6.md) — Converts host time to seconds.

### Getting sample rate information

- [`sampleRate`](avaudiotime/samplerate.md) — The sampling rate that the sample time property expresses.
- [`sampleTime`](avaudiotime/sampletime.md) — The time as a number of audio samples that the current audio device tracks.
- [`isSampleTimeValid`](avaudiotime/issampletimevalid.md) — A Boolean value that indicates whether the sample time and sample rate properties are in a valid state.

### Getting the audio timestamp

- [`audioTimeStamp`](avaudiotime/audiotimestamp.md) — The time as an audio timestamp.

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
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Audio data

- [`AVAudioFile`](avaudiofile.md) — An object that represents an audio file that the system can open for reading or writing.
- [`AVAudioPCMBuffer`](avaudiopcmbuffer.md) — An object that represents an audio buffer you use with PCM audio formats.
- [`AVAudioCompressedBuffer`](avaudiocompressedbuffer.md) — An object that represents an audio buffer that you use for compressed audio formats.
- [`AVReadOnlyAudioPCMBuffer`](avreadonlyaudiopcmbuffer.md) — A read-only, Sendable audio buffer for safe concurrent access.
- [`AVAudioBuffer`](avaudiobuffer.md) — An object that represents a buffer of audio data with a format.
- [`AVAudioFormat`](avaudioformat.md) — An object that describes the representation of an audio format.
- [`AVAudioChannelLayout`](avaudiochannellayout.md) — An object that describes the roles of a set of audio channels.
- [`AVAudioConverter`](avaudioconverter.md) — An object that converts streams of audio between formats.
- [Audio settings](audio-settings.md) — Configure audio processing settings using standard key and value constants.
