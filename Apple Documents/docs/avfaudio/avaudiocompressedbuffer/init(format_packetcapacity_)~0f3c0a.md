---
title: "init(format:packetCapacity:)"
path: /documentation/avfaudio/avaudiocompressedbuffer/init(format:packetcapacity:)
url: https://developer.apple.com/documentation/avfaudio/avaudiocompressedbuffer/init(format:packetcapacity:)
kind: init
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(format:packetCapacity:)

*Initializer*

Creates a buffer that contains constant bytes per packet of audio data in a compressed state.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(format: AVAudioFormat, packetCapacity: AVAudioPacketCount)
```

## Parameters

- `format`: The format of the audio the buffer contains.
- `packetCapacity`: The capacity of the buffer, in packets.

## Return Value

A new [`AVAudioCompressedBuffer`](../avaudiocompressedbuffer.md) instance.

## Discussion

This fails if the format is PCM or if the format has variable bytes per packet (for example, `format.streamDescription->mBytesPerPacket == 0`).

## See Also

### Creating an audio buffer

- [`init(format:packetCapacity:maximumPacketSize:)`](init(format_packetcapacity_maximumpacketsize_)~1e9058.md) — Creates a buffer that contains audio data in a compressed state.
