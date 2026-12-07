---
title: "AVAudioFile"
path: /documentation/avfaudio/avaudiofile
url: https://developer.apple.com/documentation/avfaudio/avaudiofile
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioFile

*Class*

An object that represents an audio file that the system can open for reading or writing.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioFile
```

## Overview

Regardless of the file format, you read and write using [`AVAudioPCMBuffer`](avaudiopcmbuffer.md) objects. These objects contain samples as [`AVAudioCommonFormat`](avaudiocommonformat.md) that the framework refers to as the file’s processing format. You convert to and from using the file’s actual format.

Reads and writes are always sequential. Random access is possible by setting the [`framePosition`](avaudiofile/frameposition.md) property.

## Topics

### Creating an audio file

- [`init(forReading:)`](avaudiofile/init(forreading_)~03d107.md) — Opens a file for reading using the standard, deinterleaved floating point format.
- [`init(forReading:commonFormat:interleaved:)`](avaudiofile/init(forreading_commonformat_interleaved_)~eaa335.md) — Opens a file for reading using the specified processing format.
- [`init(forWriting:settings:)`](avaudiofile/init(forwriting_settings_)~ea3786.md) — Opens a file for writing using the specified settings.
- [`init(forWriting:settings:commonFormat:interleaved:)`](avaudiofile/init(forwriting_settings_commonformat_interleaved_)~615135.md) — Opens a file for writing using a specified processing format and settings.
- [`init()`](avaudiofile/init().md) *(deprecated)*

### Reading and writing audio

- [`read(into:)`](avaudiofile/read(into_)~2abec8.md) — Reads an entire audio buffer.
- [`read(into:frameCount:)`](avaudiofile/read(into_framecount_)~9822b2.md) — Reads a portion of an audio buffer using the number of frames you specify.
- [`read(frameCount:)`](avaudiofile/read(framecount_)~8a3441.md)
- [`write(from:)`](avaudiofile/write(from_)-6qgec~37e80a.md) — Writes an audio buffer sequentially.
- [`write(from:)`](avaudiofile/write(from_)-4zfhf~f47eac.md)
- [`close()`](avaudiofile/close().md) — Closes the audio file.

### Getting audio file properties

- [`url`](avaudiofile/url.md) — The location of the audio file.
- [`fileFormat`](avaudiofile/fileformat.md) — The on-disk format of the file.
- [`processingFormat`](avaudiofile/processingformat.md) — The processing format of the file.
- [`length`](avaudiofile/length.md) — The number of sample frames in the file.
- [`AVAudioFramePosition`](avaudioframeposition.md) — A position in an audio file or stream.
- [`framePosition`](avaudiofile/frameposition.md) — The position in the file where the next read or write operation occurs.
- [`AVAudioFrameCount`](avaudioframecount.md) — A number of audio sample frames.
- [`AVAudioFileTypeKey`](avaudiofiletypekey.md) — A string that indicates the audio file type.
- [`isOpen`](avaudiofile/isopen.md) — A Boolean value that indicates whether the file is open.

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

- [`AVAudioPCMBuffer`](avaudiopcmbuffer.md) — An object that represents an audio buffer you use with PCM audio formats.
- [`AVAudioCompressedBuffer`](avaudiocompressedbuffer.md) — An object that represents an audio buffer that you use for compressed audio formats.
- [`AVReadOnlyAudioPCMBuffer`](avreadonlyaudiopcmbuffer.md) — A read-only, Sendable audio buffer for safe concurrent access.
- [`AVAudioBuffer`](avaudiobuffer.md) — An object that represents a buffer of audio data with a format.
- [`AVAudioFormat`](avaudioformat.md) — An object that describes the representation of an audio format.
- [`AVAudioChannelLayout`](avaudiochannellayout.md) — An object that describes the roles of a set of audio channels.
- [`AVAudioConverter`](avaudioconverter.md) — An object that converts streams of audio between formats.
- [`AVAudioTime`](avaudiotime.md) — An object you use to represent a moment in time.
- [Audio settings](audio-settings.md) — Configure audio processing settings using standard key and value constants.
