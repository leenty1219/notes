---
title: "int16ChannelData"
path: /documentation/avfaudio/avaudiopcmbuffer/int16channeldata
url: https://developer.apple.com/documentation/avfaudio/avaudiopcmbuffer/int16channeldata
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# int16ChannelData

*Instance Property*

The buffer’s 16-bit integer audio samples.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var int16ChannelData: UnsafePointer<UnsafeMutablePointer<Int16>>? { get }
```

## Discussion

The `int16ChannelData` property returns the buffer’s audio samples if the buffer’s format has 2-byte integer samples, or `nil` if it’s another format. For more information, see [`floatChannelData`](floatchanneldata.md).

## See Also

### Accessing PCM buffer data

- [`channelData(_:)`](channeldata(__)~54af23.md) — Returns read-only access to a specific channel’s data.
- [`mutableChannelData(_:)`](mutablechanneldata(__)~d041a6.md) — Returns mutable access to a specific channel’s data.
- [`withUnsafeAudioBufferList(_:)`](withunsafeaudiobufferlist(__)~d0d023.md) — Provides scoped read-only access to the audio buffer list.
- [`floatChannelData`](floatchanneldata.md) — The buffer’s audio samples as floating point values.
- [`frameCapacity`](framecapacity.md) — The buffer’s capacity, in audio sample frames.
- [`int32ChannelData`](int32channeldata.md) — The buffer’s 32-bit integer audio samples.
- [`stride`](stride.md) — The buffer’s number of interleaved channels.
- [`AVAudioPCMBuffer.ChannelData`](channeldata.md) — Represents read-only channel data.
- [`AVAudioPCMBuffer.MutableChannelData`](mutablechanneldata.md) — Represents mutable channel data.
