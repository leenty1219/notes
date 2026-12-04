---
title: "AVAudioPCMBuffer.MutableChannelData"
path: /documentation/avfaudio/avaudiopcmbuffer/mutablechanneldata
url: https://developer.apple.com/documentation/avfaudio/avaudiopcmbuffer/mutablechanneldata
kind: enum
module: AVFAudio
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# AVAudioPCMBuffer.MutableChannelData

*Enumeration*

Represents mutable channel data.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
enum MutableChannelData
```

## Overview

For **deinterleaved** formats:

- The span contains only the requested channel’s samples in contiguous memory

For **interleaved** formats:

- The span contains the entire interleaved buffer starting at the channel’s first sample

## Topics

### Getting typed mutable channel data

- [`AVAudioPCMBuffer.MutableChannelData.float(_:)`](mutablechanneldata/float(__)~1372db.md)
- [`AVAudioPCMBuffer.MutableChannelData.int16(_:)`](mutablechanneldata/int16(__)~deb2c1.md)
- [`AVAudioPCMBuffer.MutableChannelData.int32(_:)`](mutablechanneldata/int32(__)~c855f8.md)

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
- [`AVAudioPCMBuffer.ChannelData`](channeldata.md) — Represents read-only channel data.
