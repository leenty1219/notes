---
title: "AVAudioPCMBuffer.ChannelData"
path: /documentation/avfaudio/avaudiopcmbuffer/channeldata
url: https://developer.apple.com/documentation/avfaudio/avaudiopcmbuffer/channeldata
kind: enum
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVAudioPCMBuffer.ChannelData

*Enumeration*

Represents read-only channel data.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum ChannelData
```

## Overview

For **deinterleaved** formats:

- The span contains only the requested channel’s samples in contiguous memory

For **interleaved** formats:

- The span contains the entire interleaved buffer starting at the channel’s first sample

## Topics

### Getting typed channel data

- [`AVAudioPCMBuffer.ChannelData.float(_:)`](channeldata/float(__)~1372db.md)
- [`AVAudioPCMBuffer.ChannelData.int16(_:)`](channeldata/int16(__)~deb2c1.md)
- [`AVAudioPCMBuffer.ChannelData.int32(_:)`](channeldata/int32(__)~c855f8.md)

## See Also

### Accessing PCM buffer data

- [`channelData(_:)`](channeldata(__)~54af23.md) — Returns read-only access to a specific channel’s data.
- [`mutableChannelData(_:)`](mutablechanneldata(__)~d041a6.md) — Returns mutable access to a specific channel’s data.
- [`withUnsafeAudioBufferList(_:)`](withunsafeaudiobufferlist(__)~d0d023.md) — Provides scoped read-only access to the audio buffer list.
- [`floatChannelData`](floatchanneldata.md) — The buffer’s audio samples as floating point values.
- [`frameCapacity`](framecapacity.md) — The buffer’s capacity, in audio sample frames.
- [`int16ChannelData`](int16channeldata.md) — The buffer’s 16-bit integer audio samples.
- [`int32ChannelData`](int32channeldata.md) — The buffer’s 32-bit integer audio samples.
- [`stride`](stride.md) — The buffer’s number of interleaved channels.
- [`AVAudioPCMBuffer.MutableChannelData`](mutablechanneldata.md) — Represents mutable channel data.
