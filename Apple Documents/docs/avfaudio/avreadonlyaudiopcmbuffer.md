---
title: "AVReadOnlyAudioPCMBuffer"
path: /documentation/avfaudio/avreadonlyaudiopcmbuffer
url: https://developer.apple.com/documentation/avfaudio/avreadonlyaudiopcmbuffer
kind: struct
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVReadOnlyAudioPCMBuffer

*Structure*

A read-only, Sendable audio buffer for safe concurrent access.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
struct AVReadOnlyAudioPCMBuffer
```

## Topics

### Creating a read-only buffer

- [`init(copying:)`](avreadonlyaudiopcmbuffer/init(copying_)~6607d7.md) — Creates a read-only buffer by copying audio data from an existing PCM buffer.
- [`init(format:frameCapacity:initializingWith:)`](avreadonlyaudiopcmbuffer/init(format_framecapacity_initializingwith_)~3ebb63.md) — Creates a read-only buffer by allocating and initializing audio data via closure.
- [`init(unsafeRetaining:)`](avreadonlyaudiopcmbuffer/init(unsaferetaining_)~9cd1da.md) — Creates a read-only buffer by retaining the existing PCM buffer without copying.

### Getting buffer properties

- [`format`](avreadonlyaudiopcmbuffer/format.md)
- [`frameCapacity`](avreadonlyaudiopcmbuffer/framecapacity.md)
- [`frameLength`](avreadonlyaudiopcmbuffer/framelength.md)
- [`stride`](avreadonlyaudiopcmbuffer/stride.md)

### Accessing channel data

- [`channelData(_:)`](avreadonlyaudiopcmbuffer/channeldata(__)~54af23.md) — Returns read-only access to a specific channel’s data.
- [`withUnsafeAudioBufferList(_:)`](avreadonlyaudiopcmbuffer/withunsafeaudiobufferlist(__)~d0d023.md) — Provides scoped read-only access to the audio buffer list.
- [`AVReadOnlyAudioPCMBuffer.ChannelData`](avreadonlyaudiopcmbuffer/channeldata.md) — Represents read-only channel data.

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Audio data

- [`AVAudioFile`](avaudiofile.md) — An object that represents an audio file that the system can open for reading or writing.
- [`AVAudioPCMBuffer`](avaudiopcmbuffer.md) — An object that represents an audio buffer you use with PCM audio formats.
- [`AVAudioCompressedBuffer`](avaudiocompressedbuffer.md) — An object that represents an audio buffer that you use for compressed audio formats.
- [`AVAudioBuffer`](avaudiobuffer.md) — An object that represents a buffer of audio data with a format.
- [`AVAudioFormat`](avaudioformat.md) — An object that describes the representation of an audio format.
- [`AVAudioChannelLayout`](avaudiochannellayout.md) — An object that describes the roles of a set of audio channels.
- [`AVAudioConverter`](avaudioconverter.md) — An object that converts streams of audio between formats.
- [`AVAudioTime`](avaudiotime.md) — An object you use to represent a moment in time.
- [Audio settings](audio-settings.md) — Configure audio processing settings using standard key and value constants.
