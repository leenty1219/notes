---
title: "withUnsafeAudioBufferList(_:)"
path: /documentation/avfaudio/avaudiopcmbuffer/withunsafeaudiobufferlist(_:)
url: https://developer.apple.com/documentation/avfaudio/avaudiopcmbuffer/withunsafeaudiobufferlist(_:)
kind: method
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# withUnsafeAudioBufferList(_:)

*Instance Method*

Provides scoped read-only access to the audio buffer list.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
func withUnsafeAudioBufferList<R>(_ body: (UnsafePointer<AudioBufferList>) throws -> R) rethrows -> R
```

## Parameters

- `body`: A closure that receives a pointer to the audio buffer list.

## Return Value

The value returned by the closure.

## See Also

### Accessing PCM buffer data

- [`channelData(_:)`](channeldata(__)~54af23.md) — Returns read-only access to a specific channel’s data.
- [`mutableChannelData(_:)`](mutablechanneldata(__)~d041a6.md) — Returns mutable access to a specific channel’s data.
- [`floatChannelData`](floatchanneldata.md) — The buffer’s audio samples as floating point values.
- [`frameCapacity`](framecapacity.md) — The buffer’s capacity, in audio sample frames.
- [`int16ChannelData`](int16channeldata.md) — The buffer’s 16-bit integer audio samples.
- [`int32ChannelData`](int32channeldata.md) — The buffer’s 32-bit integer audio samples.
- [`stride`](stride.md) — The buffer’s number of interleaved channels.
- [`AVAudioPCMBuffer.ChannelData`](channeldata.md) — Represents read-only channel data.
- [`AVAudioPCMBuffer.MutableChannelData`](mutablechanneldata.md) — Represents mutable channel data.
