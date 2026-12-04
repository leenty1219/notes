---
title: "AVAudioChannelLayout"
path: /documentation/avfaudio/avaudiochannellayout
url: https://developer.apple.com/documentation/avfaudio/avaudiochannellayout
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioChannelLayout

*Class*

An object that describes the roles of a set of audio channels.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioChannelLayout
```

## Overview

The `AVAudioChannelLayout` class is a thin wrapper for Core Audio’s [`AudioChannelLayout`](../coreaudiotypes/audiochannellayout.md).

## Topics

### Creating an audio channel layout

- [`init(layout:)`](avaudiochannellayout/init(layout_)~6bfc1d.md) — Creates an audio channel layout object from an existing one.
- [`init(layoutTag:)`](avaudiochannellayout/init(layouttag_)~e80986.md) — Creates an audio channel layout object from a layout tag.

### Getting audio channel layout properties

- [`AVAudioChannelCount`](avaudiochannelcount.md) — The number of audio channels.
- [`channelCount`](avaudiochannellayout/channelcount.md) — The number of channels of audio data.
- [`layout`](avaudiochannellayout/layout.md) — The underlying audio channel layout.
- [`layoutTag`](avaudiochannellayout/layouttag.md) — The audio channel’s underlying layout tag.
- [`isEqual(_:)`](avaudiochannellayout/isequal(__)~bb77a6.md) — Indicates whether another audio channel layout is exactly equal to the current layout.

### Initializers

- [`init(coder:)`](avaudiochannellayout/init(coder_)~4dd5ba.md)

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
- [`AVAudioFormat`](avaudioformat.md) — An object that describes the representation of an audio format.
- [`AVAudioConverter`](avaudioconverter.md) — An object that converts streams of audio between formats.
- [`AVAudioTime`](avaudiotime.md) — An object you use to represent a moment in time.
- [Audio settings](audio-settings.md) — Configure audio processing settings using standard key and value constants.
