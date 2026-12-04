---
title: "mFormatFlags"
path: /documentation/coreaudiotypes/audiostreambasicdescription/mformatflags
url: https://developer.apple.com/documentation/coreaudiotypes/audiostreambasicdescription/mformatflags
kind: property
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# mFormatFlags

*Instance Property*

Format-specific flags to specify details of the format.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var mFormatFlags: AudioFormatFlags
```

## Discussion

Set to `0` to indicate no format flags.

## See Also

### Inspecting a description

- [`mFormatID`](mformatid.md) — An identifier specifying the general audio data format in the stream.
- [`mSampleRate`](msamplerate.md) — The number of frames per second of the data in the stream, when playing the stream at normal speed.
- [`mBitsPerChannel`](mbitsperchannel.md) — The number of bits for one audio sample.
- [`mBytesPerFrame`](mbytesperframe.md) — The number of bytes from the start of one frame to the start of the next frame in an audio buffer.
- [`mChannelsPerFrame`](mchannelsperframe.md) — The number of channels in each frame of audio data.
- [`mBytesPerPacket`](mbytesperpacket.md) — The number of bytes in a packet of audio data.
- [`mFramesPerPacket`](mframesperpacket.md) — The number of frames in a packet of audio data.
- [`mReserved`](mreserved.md) — The amount to pad the structure to force an even 8-byte alignment.
