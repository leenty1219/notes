---
title: "byteLength"
path: /documentation/avfaudio/avaudiocompressedbuffer/bytelength
url: https://developer.apple.com/documentation/avfaudio/avaudiocompressedbuffer/bytelength
kind: property
module: AVFAudio
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# byteLength

*Instance Property*

The number of valid bytes in the buffer.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
var byteLength: UInt32 { get set }
```

## Discussion

You can change this value as part of an operation that modifies the contents.

## See Also

### Getting audio buffer properties

- [`byteCapacity`](bytecapacity.md) — The number of packets the buffer contains.
- [`data`](data.md) — The audio buffer’s data bytes.
- [`maximumPacketSize`](maximumpacketsize.md) — The maximum size of a packet, in bytes.
- [`packetCapacity`](packetcapacity.md) — The total number of packets that the buffer can contain.
- [`packetCount`](packetcount.md) — The number of packets currently in the buffer.
- [`AVAudioPacketCount`](../avaudiopacketcount.md) — The number of packets of audio data.
- [`packetDescriptions`](packetdescriptions.md) — The buffer’s array of packet descriptions.
- [`packetDependencies`](packetdependencies-3a6ln.md) — The buffer’s array of packet dependencies.
