---
title: "frameLength"
path: /documentation/avfaudio/avaudiopcmbuffer/framelength
url: https://developer.apple.com/documentation/avfaudio/avaudiopcmbuffer/framelength
kind: property
module: AVFAudio
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# frameLength

*Instance Property*

The current number of valid sample frames in the buffer.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var frameLength: AVAudioFrameCount { get set }
```

## Discussion

By default, the `frameLength` property doesn’t have a useful value upon creation, so you must set this property before using the buffer. The length must be less than or equal to the [`frameCapacity`](framecapacity.md) of the buffer. For deinterleaved formats, [`frameCapacity`](framecapacity.md) refers to the size of one channel’s worth of audio samples.

You may modify the length of the buffer as part of an operation that modifies its contents. Modifying `frameLength` updates the `mDataByteSize` field in each of the underlying [`AudioBufferList`](../../coreaudiotypes/audiobufferlist.md) structure’s `AudioBuffer` properties correspondingly, and vice versa.

## See Also

### Related Documentation

- [`frameCapacity`](framecapacity.md) — The buffer’s capacity, in audio sample frames.
