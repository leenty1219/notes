---
title: "mutableAudioBufferList"
path: /documentation/avfaudio/avaudiobuffer/mutableaudiobufferlist
url: https://developer.apple.com/documentation/avfaudio/avaudiobuffer/mutableaudiobufferlist
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# mutableAudioBufferList

*Instance Property*

A mutable version of the buffer’s underlying audio buffer list.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var mutableAudioBufferList: UnsafeMutablePointer<AudioBufferList> { get }
```

## Discussion

You use this with some lower-level Core Audio and Audio Toolbox APIs that require a mutable [`AudioBufferList`](../../coreaudiotypes/audiobufferlist.md) (for example, the [`AudioConverterConvertComplexBuffer(_:_:_:_:)`](../../audiotoolbox/audioconverterconvertcomplexbuffer(________)~166f9c.md) function).

The `mDataByteSize` fields of this audio buffer list express the buffer’s current [`frameCapacity`](../avaudiopcmbuffer/framecapacity.md). If you alter the capacity, modify the buffer’s `frameLength` to match.

## See Also

### Getting the audio buffers

- [`audioBufferList`](audiobufferlist.md) — The buffer’s underlying audio buffer list.
