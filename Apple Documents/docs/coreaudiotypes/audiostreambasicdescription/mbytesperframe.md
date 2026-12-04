---
title: "mBytesPerFrame"
path: /documentation/coreaudiotypes/audiostreambasicdescription/mbytesperframe
url: https://developer.apple.com/documentation/coreaudiotypes/audiostreambasicdescription/mbytesperframe
kind: property
module: Core Audio Types
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+"
---

# mBytesPerFrame

*Instance Property*

The number of bytes from the start of one frame to the start of the next frame in an audio buffer.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 3.0+

```swift
var mBytesPerFrame: UInt32
```

## Discussion

For an audio buffer containing *interleaved* data for *n* channels, with each sample of type `AudioSampleType`, calculate the value for this field as follows:

```objc
mBytesPerFrame = n * sizeof (AudioSampleType);
```

For an audio buffer containing *noninterleaved* (monophonic) data, also using `AudioSampleType` samples, calculate the value for this field as follows:

```objc
mBytesPerFrame = sizeof (AudioSampleType);
```

Set this field to `0` for compressed formats.

## See Also

### Inspecting a description

- [`mFormatID`](mformatid.md) — An identifier specifying the general audio data format in the stream.
- [`mFormatFlags`](mformatflags.md) — Format-specific flags to specify details of the format.
- [`mSampleRate`](msamplerate.md) — The number of frames per second of the data in the stream, when playing the stream at normal speed.
- [`mBitsPerChannel`](mbitsperchannel.md) — The number of bits for one audio sample.
- [`mChannelsPerFrame`](mchannelsperframe.md) — The number of channels in each frame of audio data.
- [`mBytesPerPacket`](mbytesperpacket.md) — The number of bytes in a packet of audio data.
- [`mFramesPerPacket`](mframesperpacket.md) — The number of frames in a packet of audio data.
- [`mReserved`](mreserved.md) — The amount to pad the structure to force an even 8-byte alignment.
