---
title: "AVAudioPCMBuffer"
path: /documentation/avfaudio/avaudiopcmbuffer
url: https://developer.apple.com/documentation/avfaudio/avaudiopcmbuffer
kind: class
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioPCMBuffer

*Class*

An object that represents an audio buffer you use with PCM audio formats.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioPCMBuffer
```

## Overview

The PCM buffer class provides methods that are useful for manipulating buffers of audio in PCM format.

## Topics

### Creating a PCM audio buffer

- [`init(pcmFormat:frameCapacity:)`](avaudiopcmbuffer/init(pcmformat_framecapacity_)-5jhd5~d38e29.md) — Creates a PCM audio buffer instance for PCM audio data.
- [`init(pcmFormat:bufferListNoCopy:deallocator:)`](avaudiopcmbuffer/init(pcmformat_bufferlistnocopy_deallocator_)-9iwe7~b28cc3.md) — Creates a PCM audio buffer instance without copying samples, for PCM audio data, with a specified buffer list and a deallocator closure.
- [`init(copying:)`](avaudiopcmbuffer/init(copying_)-68es5~389a95.md) — Creates a mutable buffer by copying another PCM buffer’s audio data.
- [`init(copying:)`](avaudiopcmbuffer/init(copying_)-875xm~a1a32e.md) — Creates a mutable buffer by copying a read-only buffer’s audio data.

### Managing the frame length

- [`frameLength`](avaudiopcmbuffer/framelength.md) — The current number of valid sample frames in the buffer.

### Accessing PCM buffer data

- [`channelData(_:)`](avaudiopcmbuffer/channeldata(__)~54af23.md) — Returns read-only access to a specific channel’s data.
- [`mutableChannelData(_:)`](avaudiopcmbuffer/mutablechanneldata(__)~d041a6.md) — Returns mutable access to a specific channel’s data.
- [`withUnsafeAudioBufferList(_:)`](avaudiopcmbuffer/withunsafeaudiobufferlist(__)~d0d023.md) — Provides scoped read-only access to the audio buffer list.
- [`floatChannelData`](avaudiopcmbuffer/floatchanneldata.md) — The buffer’s audio samples as floating point values.
- [`frameCapacity`](avaudiopcmbuffer/framecapacity.md) — The buffer’s capacity, in audio sample frames.
- [`int16ChannelData`](avaudiopcmbuffer/int16channeldata.md) — The buffer’s 16-bit integer audio samples.
- [`int32ChannelData`](avaudiopcmbuffer/int32channeldata.md) — The buffer’s 32-bit integer audio samples.
- [`stride`](avaudiopcmbuffer/stride.md) — The buffer’s number of interleaved channels.
- [`AVAudioPCMBuffer.ChannelData`](avaudiopcmbuffer/channeldata.md) — Represents read-only channel data.
- [`AVAudioPCMBuffer.MutableChannelData`](avaudiopcmbuffer/mutablechanneldata.md) — Represents mutable channel data.

### Initializers

- [`init(PCMFormat:bufferListNoCopy:deallocator:)`](avaudiopcmbuffer/init(pcmformat_bufferlistnocopy_deallocator_)-2ms1j~b1e523.md)
- [`init(PCMFormat:frameCapacity:)`](avaudiopcmbuffer/init(pcmformat_framecapacity_)-7scyk~61a8de.md)

## Relationships

### Inherits From

- [`AVAudioBuffer`](avaudiobuffer.md) — An object that represents a buffer of audio data with a format.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](../foundation/nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Audio data

- [`AVAudioFile`](avaudiofile.md) — An object that represents an audio file that the system can open for reading or writing.
- [`AVAudioCompressedBuffer`](avaudiocompressedbuffer.md) — An object that represents an audio buffer that you use for compressed audio formats.
- [`AVReadOnlyAudioPCMBuffer`](avreadonlyaudiopcmbuffer.md) — A read-only, Sendable audio buffer for safe concurrent access.
- [`AVAudioBuffer`](avaudiobuffer.md) — An object that represents a buffer of audio data with a format.
- [`AVAudioFormat`](avaudioformat.md) — An object that describes the representation of an audio format.
- [`AVAudioChannelLayout`](avaudiochannellayout.md) — An object that describes the roles of a set of audio channels.
- [`AVAudioConverter`](avaudioconverter.md) — An object that converts streams of audio between formats.
- [`AVAudioTime`](avaudiotime.md) — An object you use to represent a moment in time.
- [Audio settings](audio-settings.md) — Configure audio processing settings using standard key and value constants.
