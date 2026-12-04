---
title: "init(format:packetCapacity:maximumPacketSize:)"
path: /documentation/avfaudio/avaudiocompressedbuffer/init(format:packetcapacity:maximumpacketsize:)
url: https://developer.apple.com/documentation/avfaudio/avaudiocompressedbuffer/init(format:packetcapacity:maximumpacketsize:)
kind: init
module: AVFAudio
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(format:packetCapacity:maximumPacketSize:)

*Initializer*

Creates a buffer that contains audio data in a compressed state.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(format: AVAudioFormat, packetCapacity: AVAudioPacketCount, maximumPacketSize: Int)
```

## Parameters

- `format`: The format of the audio the buffer contains.
- `packetCapacity`: The capacity of the buffer, in packets.
- `maximumPacketSize`: The maximum size in bytes of a packet in a compressed state.

## Return Value

A new [`AVAudioCompressedBuffer`](../avaudiocompressedbuffer.md) instance.

## Discussion

You can obtain the maximum packet size from the [`maximumOutputPacketSize`](../avaudioconverter/maximumoutputpacketsize.md) property of an [`AVAudioConverter`](../avaudioconverter.md) you configure for encoding this format.

The method raises an exception if the format is PCM.

## See Also

### Creating an audio buffer

- [`init(format:packetCapacity:)`](init(format_packetcapacity_)~0f3c0a.md) — Creates a buffer that contains constant bytes per packet of audio data in a compressed state.
