---
title: "AVAudioFormat"
path: /documentation/avfaudio/avaudioformat
url: https://developer.apple.com/documentation/avfaudio/avaudioformat
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioFormat

*Class*

An object that describes the representation of an audio format.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioFormat
```

## Overview

The [`AVAudioFormat`](avaudioformat.md) class wraps Core Audio’s [`AudioStreamBasicDescription`](../coreaudiotypes/audiostreambasicdescription.md), and includes convenience initializers and accessors for common formats, including Core Audio’s standard deinterleaved 32-bit floating point format.

Instances of this class are immutable.

## Topics

### Creating an audio format

- [`init(standardFormatWithSampleRate:channelLayout:)`](avaudioformat/init(standardformatwithsamplerate_channellayout_)~6797e6.md) — Creates an audio format instance as a deinterleaved float with the specified sample rate and channel layout.
- [`init(standardFormatWithSampleRate:channels:)`](avaudioformat/init(standardformatwithsamplerate_channels_)~ed35de.md) — Creates an audio format instance with the specified sample rate and channel count.
- [`init(commonFormat:sampleRate:channels:interleaved:)`](avaudioformat/init(commonformat_samplerate_channels_interleaved_)~4fd591.md) — Creates an audio format instance.
- [`init(commonFormat:sampleRate:interleaved:channelLayout:)`](avaudioformat/init(commonformat_samplerate_interleaved_channellayout_)~eeea8e.md) — Creates an audio format instance with the specified audio format, sample rate, interleaved state, and channel layout.
- [`init(settings:)`](avaudioformat/init(settings_)~3dd27f.md) — Creates an audio format instance using the specified settings dictionary.
- [`init(streamDescription:)`](avaudioformat/init(streamdescription_)~035f78.md) — Creates an audio format instance from a stream description.
- [`init(streamDescription:channelLayout:)`](avaudioformat/init(streamdescription_channellayout_)~d98ee8.md) — Creates an audio format instance from a stream description and channel layout.
- [`init(formatDescription:)`](avaudioformat/init(formatdescription_)~9afb29.md)
- [`init(cmAudioFormatDescription:)`](avaudioformat/init(cmaudioformatdescription_)-8rdfj~ce00d5.md) — Creates an audio format instance from a Core Media audio format description. *(deprecated)*

### Getting the audio stream description

- [`streamDescription`](avaudioformat/streamdescription.md) — The audio format properties of a stream of audio data.

### Comparing instances

- [`isEqual(_:)`](avaudioformat/isequal(__)~bb77a6.md) — Indicates whether the audio format instance and a specified object are functionally equivalent.

### Getting audio format values

- [`sampleRate`](avaudioformat/samplerate.md) — The audio format sampling rate, in hertz.
- [`channelCount`](avaudioformat/channelcount.md) — The number of channels of audio data.
- [`channelLayout`](avaudioformat/channellayout.md) — The underlying audio channel layout.
- [`formatDescription`](avaudioformat/formatdescription.md) — The audio format description to use with Core Media APIs.

### Determining the audio format

- [`isInterleaved`](avaudioformat/isinterleaved.md) — A Boolean value that indicates whether the samples mix into one stream.
- [`isStandard`](avaudioformat/isstandard.md) — A Boolean value that indicates whether the format is in a deinterleaved native-endian float state.
- [`commonFormat`](avaudioformat/commonformat.md) — The common format identifier instance.
- [`AVAudioCommonFormat`](avaudiocommonformat.md) — The format options that describe common audio formats.
- [`settings`](avaudioformat/settings.md) — A dictionary that represents the format as a dictionary using audio setting keys.
- [`magicCookie`](avaudioformat/magiccookie.md) — An object that contains metadata that encoders and decoders require.

### Initializers

- [`init(CMAudioFormatDescription:)`](avaudioformat/init(cmaudioformatdescription_)-2tldd~790b39.md) *(deprecated)*
- [`init(coder:)`](avaudioformat/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](../foundation/nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Audio data

- [`AVAudioFile`](avaudiofile.md) — An object that represents an audio file that the system can open for reading or writing.
- [`AVAudioPCMBuffer`](avaudiopcmbuffer.md) — An object that represents an audio buffer you use with PCM audio formats.
- [`AVAudioCompressedBuffer`](avaudiocompressedbuffer.md) — An object that represents an audio buffer that you use for compressed audio formats.
- [`AVReadOnlyAudioPCMBuffer`](avreadonlyaudiopcmbuffer.md) — A read-only, Sendable audio buffer for safe concurrent access.
- [`AVAudioBuffer`](avaudiobuffer.md) — An object that represents a buffer of audio data with a format.
- [`AVAudioChannelLayout`](avaudiochannellayout.md) — An object that describes the roles of a set of audio channels.
- [`AVAudioConverter`](avaudioconverter.md) — An object that converts streams of audio between formats.
- [`AVAudioTime`](avaudiotime.md) — An object you use to represent a moment in time.
- [Audio settings](audio-settings.md) — Configure audio processing settings using standard key and value constants.
