---
title: "AVAudioCompressedBuffer"
path: /documentation/avfaudio/avaudiocompressedbuffer
url: https://developer.apple.com/documentation/avfaudio/avaudiocompressedbuffer
kind: class
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# AVAudioCompressedBuffer

*Class*

An object that represents an audio buffer that you use for compressed audio formats.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class AVAudioCompressedBuffer
```

## Topics

### Creating an audio buffer

- [`init(format:packetCapacity:)`](avaudiocompressedbuffer/init(format_packetcapacity_)~0f3c0a.md) — Creates a buffer that contains constant bytes per packet of audio data in a compressed state.
- [`init(format:packetCapacity:maximumPacketSize:)`](avaudiocompressedbuffer/init(format_packetcapacity_maximumpacketsize_)~1e9058.md) — Creates a buffer that contains audio data in a compressed state.

### Getting audio buffer properties

- [`byteCapacity`](avaudiocompressedbuffer/bytecapacity.md) — The number of packets the buffer contains.
- [`byteLength`](avaudiocompressedbuffer/bytelength.md) — The number of valid bytes in the buffer.
- [`data`](avaudiocompressedbuffer/data.md) — The audio buffer’s data bytes.
- [`maximumPacketSize`](avaudiocompressedbuffer/maximumpacketsize.md) — The maximum size of a packet, in bytes.
- [`packetCapacity`](avaudiocompressedbuffer/packetcapacity.md) — The total number of packets that the buffer can contain.
- [`packetCount`](avaudiocompressedbuffer/packetcount.md) — The number of packets currently in the buffer.
- [`AVAudioPacketCount`](avaudiopacketcount.md) — The number of packets of audio data.
- [`packetDescriptions`](avaudiocompressedbuffer/packetdescriptions.md) — The buffer’s array of packet descriptions.
- [`packetDependencies`](avaudiocompressedbuffer/packetdependencies-3a6ln.md) — The buffer’s array of packet dependencies.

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
- [`AVAudioPCMBuffer`](avaudiopcmbuffer.md) — An object that represents an audio buffer you use with PCM audio formats.
- [`AVReadOnlyAudioPCMBuffer`](avreadonlyaudiopcmbuffer.md) — A read-only, Sendable audio buffer for safe concurrent access.
- [`AVAudioBuffer`](avaudiobuffer.md) — An object that represents a buffer of audio data with a format.
- [`AVAudioFormat`](avaudioformat.md) — An object that describes the representation of an audio format.
- [`AVAudioChannelLayout`](avaudiochannellayout.md) — An object that describes the roles of a set of audio channels.
- [`AVAudioConverter`](avaudioconverter.md) — An object that converts streams of audio between formats.
- [`AVAudioTime`](avaudiotime.md) — An object you use to represent a moment in time.
- [Audio settings](audio-settings.md) — Configure audio processing settings using standard key and value constants.
